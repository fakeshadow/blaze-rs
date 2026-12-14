//! Blaze HTTP Redirector (`POST /redirector/getServerInstance`) XML2, JSON, and Heat2 codecs.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::net::Ipv4Addr;

use crate::heat2::{Tag, TdfStruct, TdfValue, WireType, scan_tdf_root_strings};
use crate::rest::base64;

/// Supported Redirector HTTP content types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectorWireFormat {
    Xml,
    Json,
    Heat2,
}

impl RedirectorWireFormat {
    /// Parse an explicit media type (`application/json`, `application/heat`, or `application/xml`),
    /// returning `None` for wildcards (`*/*`) or unrecognized values.
    pub fn parse_explicit(ct: &str) -> Option<Self> {
        if contains_ascii_ci(ct, b"application/json") || contains_ascii_ci(ct, b"text/json") {
            Some(Self::Json)
        } else if contains_ascii_ci(ct, b"application/heat") {
            Some(Self::Heat2)
        } else if contains_ascii_ci(ct, b"application/xml") || contains_ascii_ci(ct, b"text/xml") {
            Some(Self::Xml)
        } else {
            None
        }
    }

    pub fn from_content_type(ct: Option<&str>) -> Self {
        ct.and_then(Self::parse_explicit).unwrap_or(Self::Xml)
    }

    /// Negotiate response format from `Accept` and `Content-Type` headers without letting
    /// `Accept: */*` override an explicit `Content-Type` (`application/json` or `application/heat`).
    pub fn negotiate(accept: Option<&str>, content_type: Option<&str>) -> Self {
        accept
            .and_then(Self::parse_explicit)
            .or_else(|| content_type.and_then(Self::parse_explicit))
            .unwrap_or(Self::Xml)
    }

    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Xml => "application/xml",
            Self::Json => "application/json",
            Self::Heat2 => "application/heat",
        }
    }
}

/// Zero-copy diagnostic metadata extracted from a Redirector `ServerInstanceRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedServerInstanceRequest<'a> {
    pub service_name: Option<Cow<'a, str>>,
    pub platform: Option<Cow<'a, str>>,
    pub environment: Option<Cow<'a, str>>,
    pub client_name: Option<Cow<'a, str>>,
    pub client_version: Option<Cow<'a, str>>,
    pub blaze_sdk_version: Option<Cow<'a, str>>,
    pub dirty_sdk_version: Option<Cow<'a, str>>,
    pub client_sku_id: Option<Cow<'a, str>>,
    pub profile: Option<Cow<'a, str>>,
    pub first_party_id_present: bool,
}

impl<'a> ParsedServerInstanceRequest<'a> {
    /// Convert all borrowed string slices into owned `'static` values.
    #[must_use]
    pub fn into_owned(self) -> ParsedServerInstanceRequest<'static> {
        let own = |c: Option<Cow<'a, str>>| c.map(|v| Cow::Owned(v.into_owned()));
        ParsedServerInstanceRequest {
            service_name: own(self.service_name),
            platform: own(self.platform),
            environment: own(self.environment),
            client_name: own(self.client_name),
            client_version: own(self.client_version),
            blaze_sdk_version: own(self.blaze_sdk_version),
            dirty_sdk_version: own(self.dirty_sdk_version),
            client_sku_id: own(self.client_sku_id),
            profile: own(self.profile),
            first_party_id_present: self.first_party_id_present,
        }
    }

    /// Extract non-sensitive metadata fields from an already-decoded Heat2 [`TdfStruct`].
    pub fn from_tdf_struct(s: &'a TdfStruct) -> Self {
        let str_field = |tag| s.get_str(tag).map(Cow::Borrowed);
        Self {
            service_name: str_field("NAME"),
            platform: str_field("PLAT"),
            environment: str_field("ENV"),
            client_name: str_field("CLNT"),
            client_version: str_field("CVER"),
            blaze_sdk_version: str_field("BSDK"),
            dirty_sdk_version: str_field("DSDK"),
            client_sku_id: str_field("CSKU"),
            profile: str_field("PROF"),
            first_party_id_present: s.contains("FPID"),
        }
    }

    /// Extract non-sensitive metadata fields from an already-decoded Blaze 2.x
    /// [`crate::heat2_v2::Heat2Struct`].
    pub fn from_heat2_v2(s: &'a crate::heat2_v2::Heat2Struct) -> Self {
        let str_field = |tag| {
            s.get_string(Tag::from_str_const(tag))
                .ok()
                .flatten()
                .map(Cow::Borrowed)
        };
        Self {
            service_name: str_field("NAME"),
            platform: str_field("PLAT"),
            environment: str_field("ENV"),
            client_name: str_field("CLNT"),
            client_version: str_field("CVER"),
            blaze_sdk_version: str_field("BSDK"),
            dirty_sdk_version: str_field("DSDK"),
            client_sku_id: str_field("CSKU"),
            profile: str_field("PROF"),
            first_party_id_present: s.get(Tag::from_str_const("FPID")).is_some(),
        }
    }

    fn assign_named_field(&mut self, key: &str, value: Cow<'a, str>) {
        let slot = if key.eq_ignore_ascii_case("name") {
            &mut self.service_name
        } else if key.eq_ignore_ascii_case("platform") {
            &mut self.platform
        } else if key.eq_ignore_ascii_case("environment") {
            &mut self.environment
        } else if key.eq_ignore_ascii_case("clientname") {
            &mut self.client_name
        } else if key.eq_ignore_ascii_case("clientversion") {
            &mut self.client_version
        } else if key.eq_ignore_ascii_case("blazesdkversion") {
            &mut self.blaze_sdk_version
        } else if key.eq_ignore_ascii_case("dirtysdkversion") {
            &mut self.dirty_sdk_version
        } else if key.eq_ignore_ascii_case("clientskuid") {
            &mut self.client_sku_id
        } else if key.eq_ignore_ascii_case("connectionprofile") {
            &mut self.profile
        } else {
            return;
        };
        if slot.is_none() {
            *slot = Some(value);
        }
    }
}

/// Parse non-sensitive metadata fields from an XML2, JSON, or Heat2 `ServerInstanceRequest`
/// without heap allocations in the common unescaped UTF-8 / Heat2 path.
pub fn parse_server_instance_request<'a>(
    format: RedirectorWireFormat,
    body: &'a [u8],
) -> ParsedServerInstanceRequest<'a> {
    match format {
        RedirectorWireFormat::Xml => parse_xml_server_instance_request(body),
        RedirectorWireFormat::Json => parse_json_server_instance_request(body).unwrap_or_default(),
        RedirectorWireFormat::Heat2 => parse_heat2_server_instance_request(body),
    }
}

const TAG_NAME: Tag = Tag::from_str_const("NAME");
const TAG_PLAT: Tag = Tag::from_str_const("PLAT");
const TAG_ENV: Tag = Tag::from_str_const("ENV");
const TAG_CLNT: Tag = Tag::from_str_const("CLNT");
const TAG_CVER: Tag = Tag::from_str_const("CVER");
const TAG_BSDK: Tag = Tag::from_str_const("BSDK");
const TAG_DSDK: Tag = Tag::from_str_const("DSDK");
const TAG_CSKU: Tag = Tag::from_str_const("CSKU");
const TAG_PROF: Tag = Tag::from_str_const("PROF");
const TAG_FPID: Tag = Tag::from_str_const("FPID");

fn parse_heat2_server_instance_request<'a>(body: &'a [u8]) -> ParsedServerInstanceRequest<'a> {
    let mut parsed = ParsedServerInstanceRequest::default();
    if scan_tdf_root_strings(body, |tag, str_val| match tag {
        TAG_FPID => parsed.first_party_id_present = true,
        TAG_NAME => {
            if let Some(s) = str_val {
                parsed.service_name = Some(Cow::Borrowed(s));
            }
        }
        TAG_PLAT => {
            if let Some(s) = str_val {
                parsed.platform = Some(Cow::Borrowed(s));
            }
        }
        TAG_ENV => {
            if let Some(s) = str_val {
                parsed.environment = Some(Cow::Borrowed(s));
            }
        }
        TAG_CLNT => {
            if let Some(s) = str_val {
                parsed.client_name = Some(Cow::Borrowed(s));
            }
        }
        TAG_CVER => {
            if let Some(s) = str_val {
                parsed.client_version = Some(Cow::Borrowed(s));
            }
        }
        TAG_BSDK => {
            if let Some(s) = str_val {
                parsed.blaze_sdk_version = Some(Cow::Borrowed(s));
            }
        }
        TAG_DSDK => {
            if let Some(s) = str_val {
                parsed.dirty_sdk_version = Some(Cow::Borrowed(s));
            }
        }
        TAG_CSKU => {
            if let Some(s) = str_val {
                parsed.client_sku_id = Some(Cow::Borrowed(s));
            }
        }
        TAG_PROF => {
            if let Some(s) = str_val {
                parsed.profile = Some(Cow::Borrowed(s));
            }
        }
        _ => {}
    })
    .is_err()
    {
        return ParsedServerInstanceRequest::default();
    }
    parsed
}

/// Encode `Blaze::Redirector::ServerInstanceInfo` as Blaze XML2 (`application/xml`).
pub fn encode_server_instance_info_xml(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
) -> String {
    encode_server_instance_info_xml_full(hostname, ip, port, secure, 0, &[])
}

/// Encode `Blaze::Redirector::ServerInstanceInfo` as Blaze XML2 (`application/xml`), including
/// optional `defaultDnsAddress` and base64-encoded `certificateList` blobs.
pub fn encode_server_instance_info_xml_full(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
    default_dns_addr: u32,
    certificates: &[Vec<u8>],
) -> String {
    let ip_u32 = u32::from(ip);
    let secu = u8::from(secure);
    let escaped_host = xml_escape(hostname);
    let cert_xml = if certificates.is_empty() {
        "  <certificatelist/>\n".to_owned()
    } else {
        let mut s = String::from("  <certificatelist>\n");
        for cert in certificates {
            let _ = writeln!(
                s,
                "    <member enc=\"base64\" count=\"{}\">{}</member>",
                cert.len(),
                base64::encode(cert)
            );
        }
        s.push_str("  </certificatelist>\n");
        s
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<serverinstanceinfo>\n\
  <address member=\"0\">\n\
    <valu>\n\
      <hostname>{escaped_host}</hostname>\n\
      <ip>{ip_u32}</ip>\n\
      <port>{port}</port>\n\
    </valu>\n\
  </address>\n\
  <addressremaps/>\n\
{cert_xml}\
  <defaultdnsaddress>{default_dns_addr}</defaultdnsaddress>\n\
  <messages/>\n\
  <nameremaps/>\n\
  <secure>{secu}</secure>\n\
</serverinstanceinfo>\n"
    )
}

/// Encode `Blaze::Redirector::ServerInstanceInfo` as Blaze JSON (`application/json`).
pub fn encode_server_instance_info_json(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
) -> String {
    encode_server_instance_info_json_full(hostname, ip, port, secure, 0, &[])
}

/// Encode `Blaze::Redirector::ServerInstanceInfo` as Blaze JSON (`application/json`), including
/// optional `defaultDnsAddress` and base64-encoded `certificateList` blobs.
pub fn encode_server_instance_info_json_full(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
    default_dns_addr: u32,
    certificates: &[Vec<u8>],
) -> String {
    let certs_b64: Vec<String> = certificates.iter().map(|c| base64::encode(c)).collect();
    serde_json::json!({
        "address": {
            "ipAddress": {
                "hostname": hostname,
                "ip": u32::from(ip),
                "port": port
            }
        },
        "addressRemaps": [],
        "certificateList": certs_b64,
        "defaultDnsAddress": default_dns_addr,
        "messages": [],
        "nameRemaps": [],
        "secure": secure
    })
    .to_string()
}

/// Encode `Blaze::Redirector::ServerInstanceError` as Blaze XML2 (`application/xml`).
pub fn encode_server_instance_error_xml<S: AsRef<str>>(
    messages: impl IntoIterator<Item = S>,
) -> String {
    let items: String = messages
        .into_iter()
        .map(|m| format!("    <member>{}</member>\n", xml_escape(m.as_ref())))
        .collect();
    if items.is_empty() {
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<serverinstanceerror>\n  <messages/>\n</serverinstanceerror>\n".to_owned()
    } else {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<serverinstanceerror>\n  <messages>\n{items}  </messages>\n</serverinstanceerror>\n"
        )
    }
}

/// Encode `Blaze::Redirector::ServerInstanceError` as Blaze JSON (`application/json`).
pub fn encode_server_instance_error_json<S: AsRef<str>>(
    messages: impl IntoIterator<Item = S>,
) -> String {
    let list: Vec<String> = messages
        .into_iter()
        .map(|m| m.as_ref().to_owned())
        .collect();
    serde_json::json!({
        "serverInstanceError": {
            "messages": list,
        }
    })
    .to_string()
}

/// Build `Blaze::Redirector::ServerInstanceInfo` as a Heat2 [`TdfStruct`].
pub fn build_server_instance_info_tdf(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
    include_empty_lists: bool,
) -> TdfStruct {
    let ip_addr = TdfStruct::new()
        .with_str("HOST", hostname)
        .with_u32("IP", u32::from(ip))
        .with_u16("PORT", port);

    let mut info = TdfStruct::new()
        .with_union("ADDR", 0, Some(TdfValue::Struct(ip_addr)))
        .with_bool("SECU", secure)
        .with_i64("XDNS", 0);

    if include_empty_lists {
        info = info
            .with_list("AMAP", WireType::Struct, Vec::new())
            .with_list("CERT", WireType::Blob, Vec::new())
            .with_list("MSGS", WireType::String, Vec::new())
            .with_list("NMAP", WireType::Struct, Vec::new());
    }
    info
}

/// Case-insensitive ASCII substring search without allocating a lowercase copy.
#[must_use]
pub fn contains_ascii_ci(haystack: &str, needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    let bytes = haystack.as_bytes();
    bytes.len() >= needle.len()
        && bytes
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle))
}

fn is_xml_field_tag(tag: &[u8]) -> Option<&'static str> {
    if tag.eq_ignore_ascii_case(b"name") {
        Some("name")
    } else if tag.eq_ignore_ascii_case(b"platform") {
        Some("platform")
    } else if tag.eq_ignore_ascii_case(b"environment") {
        Some("environment")
    } else if tag.eq_ignore_ascii_case(b"clientname") {
        Some("clientname")
    } else if tag.eq_ignore_ascii_case(b"clientversion") {
        Some("clientversion")
    } else if tag.eq_ignore_ascii_case(b"blazesdkversion") {
        Some("blazesdkversion")
    } else if tag.eq_ignore_ascii_case(b"dirtysdkversion") {
        Some("dirtysdkversion")
    } else if tag.eq_ignore_ascii_case(b"clientskuid") {
        Some("clientskuid")
    } else if tag.eq_ignore_ascii_case(b"connectionprofile") {
        Some("connectionprofile")
    } else {
        None
    }
}

fn bytes_to_trimmed_cow(slice: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(slice) {
        Ok(s) => Cow::Borrowed(s.trim()),
        Err(_) => Cow::Owned(String::from_utf8_lossy(slice).trim().to_owned()),
    }
}

fn find_xml_closing_tag(body: &[u8], after_gt: usize, tag_lower: &[u8]) -> Option<usize> {
    let mut pos = after_gt;
    while let Some(rel) = body[pos..].windows(2).position(|w| w == b"</") {
        let close_start = pos + rel;
        let name_start = close_start + 2;
        let name_end = name_start + tag_lower.len();
        if name_end < body.len()
            && body[name_start..name_end].eq_ignore_ascii_case(tag_lower)
            && body[name_end] == b'>'
        {
            return Some(close_start);
        }
        pos = name_start;
    }
    None
}

fn parse_xml_server_instance_request<'a>(body: &'a [u8]) -> ParsedServerInstanceRequest<'a> {
    let mut parsed = ParsedServerInstanceRequest::default();
    let mut pos = 0;
    while let Some(rel) = body[pos..].iter().position(|&b| b == b'<') {
        let lt = pos + rel;
        let rest = &body[lt + 1..];
        if rest.starts_with(b"!--") {
            if let Some(end_rel) = rest[3..].windows(3).position(|w| w == b"-->") {
                pos = lt + 1 + 3 + end_rel + 3;
                continue;
            }
            break;
        }
        if rest.starts_with(b"/") || rest.starts_with(b"?") || rest.starts_with(b"!") {
            pos = lt + 1;
            continue;
        }
        let name_end_rel = rest
            .iter()
            .position(|&b| matches!(b, b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n'));
        let Some(name_end_rel) = name_end_rel else {
            break;
        };
        let tag_bytes = &rest[..name_end_rel];
        if tag_bytes.eq_ignore_ascii_case(b"firstpartyid") {
            parsed.first_party_id_present = true;
            pos = lt + 1 + name_end_rel;
            continue;
        }
        let Some(field_key) = is_xml_field_tag(tag_bytes) else {
            pos = lt + 1 + name_end_rel;
            continue;
        };
        let Some(gt_rel) = rest[name_end_rel..].iter().position(|&b| b == b'>') else {
            break;
        };
        let gt = lt + 1 + name_end_rel + gt_rel;
        if gt > 0 && body[gt - 1] == b'/' {
            parsed.assign_named_field(field_key, Cow::Borrowed(""));
            pos = gt + 1;
            continue;
        }
        let content_start = gt + 1;
        let Some(close_start) = find_xml_closing_tag(body, content_start, field_key.as_bytes())
        else {
            pos = content_start;
            continue;
        };
        parsed.assign_named_field(
            field_key,
            bytes_to_trimmed_cow(&body[content_start..close_start]),
        );
        pos = close_start + 2 + field_key.len() + 1;
    }
    parsed
}

const MAX_JSON_SKIP_DEPTH: usize = 32;

struct JsonScanner<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonScanner<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn consume_byte(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_str(&mut self) -> Option<Cow<'a, str>> {
        if !self.consume_byte(b'"') {
            return None;
        }
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b == b'"' {
                let s = &self.src[start..self.pos];
                self.pos += 1;
                return Some(Cow::Borrowed(s));
            }
            if b == b'\\' {
                return self.parse_escaped_str(start);
            }
            if b < 0x20 {
                return None;
            }
            self.pos += 1;
        }
        None
    }

    fn parse_escaped_str(&mut self, start: usize) -> Option<Cow<'a, str>> {
        let mut out = self.src[start..self.pos].to_owned();
        while let Some(&b) = self.bytes.get(self.pos) {
            if b == b'"' {
                self.pos += 1;
                return Some(Cow::Owned(out));
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let unit = self.read_hex4()?;
                        if (0xD800..=0xDBFF).contains(&unit) {
                            if !self.bytes.get(self.pos..)?.starts_with(b"\\u") {
                                return None;
                            }
                            self.pos += 2;
                            let low = self.read_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return None;
                            }
                            let cp = 0x10000
                                + (((u32::from(unit) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            out.push(char::from_u32(cp)?);
                        } else if (0xDC00..=0xDFFF).contains(&unit) {
                            return None;
                        } else {
                            out.push(char::from_u32(u32::from(unit))?);
                        }
                    }
                    _ => return None,
                }
            } else if b < 0x20 {
                return None;
            } else {
                let ch = self.src[self.pos..].chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn read_hex4(&mut self) -> Option<u16> {
        let slice = self.src.get(self.pos..self.pos + 4)?;
        if !slice.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        self.pos += 4;
        u16::from_str_radix(slice, 16).ok()
    }

    fn skip_value(&mut self, depth: usize) -> Option<()> {
        if depth > MAX_JSON_SKIP_DEPTH {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            b'"' => {
                let _ = self.parse_str()?;
                Some(())
            }
            b'{' => {
                self.pos += 1;
                self.skip_ws();
                if self.consume_byte(b'}') {
                    return Some(());
                }
                loop {
                    self.skip_ws();
                    let _ = self.parse_str()?;
                    self.skip_ws();
                    if !self.consume_byte(b':') {
                        return None;
                    }
                    self.skip_value(depth + 1)?;
                    self.skip_ws();
                    if self.consume_byte(b'}') {
                        return Some(());
                    }
                    if !self.consume_byte(b',') {
                        return None;
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                self.skip_ws();
                if self.consume_byte(b']') {
                    return Some(());
                }
                loop {
                    self.skip_value(depth + 1)?;
                    self.skip_ws();
                    if self.consume_byte(b']') {
                        return Some(());
                    }
                    if !self.consume_byte(b',') {
                        return None;
                    }
                }
            }
            b't' => {
                if self.bytes.get(self.pos..)?.starts_with(b"true") {
                    self.pos += 4;
                    Some(())
                } else {
                    None
                }
            }
            b'f' => {
                if self.bytes.get(self.pos..)?.starts_with(b"false") {
                    self.pos += 5;
                    Some(())
                } else {
                    None
                }
            }
            b'n' => {
                if self.bytes.get(self.pos..)?.starts_with(b"null") {
                    self.pos += 4;
                    Some(())
                } else {
                    None
                }
            }
            b'-' | b'0'..=b'9' => {
                if self.peek() == Some(b'-') {
                    self.pos += 1;
                }
                let digits_start = self.pos;
                while matches!(
                    self.peek(),
                    Some(b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                ) {
                    self.pos += 1;
                }
                (self.pos > digits_start).then_some(())
            }
            _ => None,
        }
    }

    fn parse_request_object(
        &mut self,
        allow_wrapper: bool,
        depth: usize,
    ) -> Option<(
        ParsedServerInstanceRequest<'a>,
        Option<ParsedServerInstanceRequest<'a>>,
    )> {
        if depth > MAX_JSON_SKIP_DEPTH {
            return None;
        }
        self.skip_ws();
        if !self.consume_byte(b'{') {
            return None;
        }
        let mut out = ParsedServerInstanceRequest::default();
        let mut wrapped = None;
        self.skip_ws();
        if self.consume_byte(b'}') {
            return Some((out, wrapped));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            self.skip_ws();
            if !self.consume_byte(b':') {
                return None;
            }
            self.skip_ws();
            if allow_wrapper
                && wrapped.is_none()
                && key.eq_ignore_ascii_case("serverinstancerequest")
                && self.peek() == Some(b'{')
            {
                let (inner, _) = self.parse_request_object(false, depth + 1)?;
                wrapped = Some(inner);
            } else if key.eq_ignore_ascii_case("firstpartyid") {
                out.first_party_id_present = true;
                self.skip_value(depth + 1)?;
            } else if is_known_json_field(&key) && self.peek() == Some(b'"') {
                let val = self.parse_str()?;
                out.assign_named_field(&key, val);
            } else {
                self.skip_value(depth + 1)?;
            }
            self.skip_ws();
            if self.consume_byte(b'}') {
                return Some((out, wrapped));
            }
            if !self.consume_byte(b',') {
                return None;
            }
        }
    }
}

fn is_known_json_field(key: &str) -> bool {
    key.eq_ignore_ascii_case("name")
        || key.eq_ignore_ascii_case("platform")
        || key.eq_ignore_ascii_case("environment")
        || key.eq_ignore_ascii_case("clientname")
        || key.eq_ignore_ascii_case("clientversion")
        || key.eq_ignore_ascii_case("blazesdkversion")
        || key.eq_ignore_ascii_case("dirtysdkversion")
        || key.eq_ignore_ascii_case("clientskuid")
        || key.eq_ignore_ascii_case("connectionprofile")
}

fn parse_json_server_instance_request<'a>(
    body: &'a [u8],
) -> Option<ParsedServerInstanceRequest<'a>> {
    let src = std::str::from_utf8(body).ok()?;
    let mut scanner = JsonScanner::new(src);
    scanner.skip_ws();
    if scanner.peek() != Some(b'{') {
        scanner.skip_value(0)?;
        scanner.skip_ws();
        return (scanner.pos == scanner.bytes.len()).then(ParsedServerInstanceRequest::default);
    }
    let (top, wrapped) = scanner.parse_request_object(true, 0)?;
    scanner.skip_ws();
    if scanner.pos != scanner.bytes.len() {
        return None;
    }
    Some(wrapped.unwrap_or(top))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
