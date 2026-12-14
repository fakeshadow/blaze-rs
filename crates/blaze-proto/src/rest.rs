//! Generic sans-IO EA Blaze REST / XML2 / JSON / Base64 codecs (`X-BLAZE-METHOD`, XML2 DOM,
//! generic `TdfStruct` XML2 & JSON serialization, and HTTP/1.x request envelope parsing).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use thiserror::Error;

use crate::heat2::{TdfStruct, TdfValue};
use crate::redirector_http::RedirectorWireFormat;

/// Errors returned by generic Blaze REST, XML2, JSON, and Base64 codecs.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RestError {
    #[error("unexpected end of REST/HTTP buffer")]
    UnexpectedEof,
    #[error("invalid UTF-8 string in REST payload")]
    InvalidUtf8,
    #[error("XML2 decode error: {0}")]
    InvalidXml(String),
    #[error("invalid base64 payload")]
    InvalidBase64,
    #[error("HTTP/REST parse error: {0}")]
    InvalidHttp(String),
}

/// Blaze HTTP/REST payload encoding selector (`application/xml`, `application/heat`, `application/json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BlazeContentType {
    Xml = 0,
    Heat = 2,
    Json = 4,
}

impl BlazeContentType {
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Xml => "application/xml",
            Self::Heat => "application/heat",
            Self::Json => "application/json",
        }
    }

    /// Case-insensitive HTTP `Content-Type` header matcher.
    pub fn from_header(header: &str) -> Option<Self> {
        let lower = header.trim().to_ascii_lowercase();
        if lower == "application/xml"
            || lower.starts_with("application/xml;")
            || lower == "text/xml"
            || lower.starts_with("text/xml;")
        {
            Some(Self::Xml)
        } else if lower == "application/heat" || lower.starts_with("application/heat;") {
            Some(Self::Heat)
        } else if lower == "application/json"
            || lower.starts_with("application/json;")
            || lower == "text/json"
            || lower.starts_with("text/json;")
        {
            Some(Self::Json)
        } else {
            None
        }
    }
}

impl From<BlazeContentType> for RedirectorWireFormat {
    fn from(ct: BlazeContentType) -> Self {
        match ct {
            BlazeContentType::Xml => Self::Xml,
            BlazeContentType::Heat => Self::Heat2,
            BlazeContentType::Json => Self::Json,
        }
    }
}

impl From<RedirectorWireFormat> for BlazeContentType {
    fn from(fmt: RedirectorWireFormat) -> Self {
        match fmt {
            RedirectorWireFormat::Xml => Self::Xml,
            RedirectorWireFormat::Heat2 => Self::Heat,
            RedirectorWireFormat::Json => Self::Json,
        }
    }
}

/// Standard RFC 4648 Base64 codec used by XML2 (`enc="base64"`) and Blaze REST payloads.
pub mod base64 {
    use super::RestError;

    const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(input: &[u8]) -> String {
        let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
        let mut i = 0;
        while i < input.len() {
            let b0 = u32::from(input[i]);
            let b1 = if i + 1 < input.len() {
                u32::from(input[i + 1])
            } else {
                0
            };
            let b2 = if i + 2 < input.len() {
                u32::from(input[i + 2])
            } else {
                0
            };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(ALPHA[((triple >> 18) & 0x3f) as usize] as char);
            out.push(ALPHA[((triple >> 12) & 0x3f) as usize] as char);
            if i + 1 < input.len() {
                out.push(ALPHA[((triple >> 6) & 0x3f) as usize] as char);
            } else {
                out.push('=');
            }
            if i + 2 < input.len() {
                out.push(ALPHA[(triple & 0x3f) as usize] as char);
            } else {
                out.push('=');
            }
            i += 3;
        }
        out
    }

    pub fn decode(input: &str) -> Result<Vec<u8>, RestError> {
        let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        if !clean.len().is_multiple_of(4) {
            return Err(RestError::InvalidBase64);
        }
        let mut out = Vec::with_capacity((clean.len() / 4) * 3);
        for chunk in clean.as_chunks::<4>().0 {
            let mut vals = [0u32; 4];
            let mut pad = 0usize;
            for (idx, &ch) in chunk.iter().enumerate() {
                if ch == b'=' {
                    pad += 1;
                    vals[idx] = 0;
                } else {
                    if pad > 0 {
                        return Err(RestError::InvalidBase64);
                    }
                    vals[idx] = match ch {
                        b'A'..=b'Z' => u32::from(ch - b'A'),
                        b'a'..=b'z' => u32::from(ch - b'a' + 26),
                        b'0'..=b'9' => u32::from(ch - b'0' + 52),
                        b'+' => 62,
                        b'/' => 63,
                        _ => return Err(RestError::InvalidBase64),
                    };
                }
            }
            if pad > 2 {
                return Err(RestError::InvalidBase64);
            }
            let triple = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
            out.push(((triple >> 16) & 0xff) as u8);
            if pad < 2 {
                out.push(((triple >> 8) & 0xff) as u8);
            }
            if pad == 0 {
                out.push((triple & 0xff) as u8);
            }
        }
        Ok(out)
    }
}

/// Escape XML special characters (`&`, `<`, `>`, `"`, `'`).
pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Unescape standard XML character entities.
pub fn xml_unescape(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Tag-based XML2 encoder for arbitrary [`TdfStruct`] payloads.
///
/// Uses lowercased 1..=4 character Heat2 TDF tags as element names. For schema-named
/// Redirector XML2 (`<serverinstanceinfo>`, `<hostname>`, etc.), see
/// [`crate::redirector_http::encode_server_instance_info_xml`].
pub struct Xml2Encoder;

impl Xml2Encoder {
    /// Encode a [`TdfStruct`] as Blaze XML2 (`<?xml version="1.0" encoding="UTF-8"?>` + `<root>`).
    pub fn encode(root_name: &str, data: &TdfStruct) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        out.push('<');
        out.push_str(root_name);
        out.push('>');
        Self::write_struct_body(&mut out, data);
        out.push_str("</");
        out.push_str(root_name);
        out.push('>');
        out
    }

    fn write_struct_body(out: &mut String, data: &TdfStruct) {
        for (tag, val) in data.iter() {
            let elem = tag.to_ascii_string().to_ascii_lowercase();
            Self::write_element(out, &elem, val);
        }
    }

    fn write_element(out: &mut String, name: &str, val: &TdfValue) {
        match val {
            TdfValue::Int(v) | TdfValue::TimeValue(v) => {
                let _ = write!(out, "<{name}>{v}</{name}>");
            }
            TdfValue::Float(v) => {
                let _ = write!(out, "<{name}>{v}</{name}>");
            }
            TdfValue::String(s) => {
                let _ = write!(out, "<{name}>{}</{name}>", xml_escape(s));
            }
            TdfValue::Blob(b) => {
                let _ = write!(
                    out,
                    "<{name} enc=\"base64\" count=\"{}\">{}</{name}>",
                    b.len(),
                    base64::encode(b)
                );
            }
            TdfValue::Struct(s) => {
                out.push('<');
                out.push_str(name);
                out.push('>');
                Self::write_struct_body(out, s);
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            TdfValue::List { items, .. } => {
                out.push('<');
                out.push_str(name);
                out.push('>');
                for el in items {
                    Self::write_element(out, "member", el);
                }
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            TdfValue::Map { entries, .. } => {
                out.push('<');
                out.push_str(name);
                out.push('>');
                for (k, v) in entries {
                    let key_str = match k {
                        TdfValue::String(s) => xml_escape(s),
                        TdfValue::Int(i) | TdfValue::TimeValue(i) => i.to_string(),
                        _ => String::new(),
                    };
                    let _ = write!(out, "<entry key=\"{key_str}\">");
                    match v {
                        TdfValue::Struct(s) => Self::write_struct_body(out, s),
                        TdfValue::String(s) => out.push_str(&xml_escape(s)),
                        TdfValue::Int(i) | TdfValue::TimeValue(i) => {
                            let _ = write!(out, "{i}");
                        }
                        other => Self::write_element(out, "valu", other),
                    }
                    out.push_str("</entry>");
                }
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            TdfValue::Union { active, value } => {
                let _ = write!(out, "<{name} member=\"{active}\">");
                if let Some(inner) = value {
                    Self::write_element(out, "valu", inner);
                }
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            TdfValue::VariableTdf {
                present,
                tdf_id,
                value,
            } => {
                if *present {
                    let _ = write!(out, "<{name} tdfid=\"{tdf_id}\">");
                    if let Some(inner) = value {
                        Self::write_struct_body(out, inner);
                    }
                    out.push_str("</");
                    out.push_str(name);
                    out.push('>');
                } else {
                    let _ = write!(out, "<{name}/>");
                }
            }
            TdfValue::ObjectType {
                component,
                entity_type,
            } => {
                let _ = write!(out, "<{name}>{component}/{entity_type}</{name}>");
            }
            TdfValue::ObjectId {
                component,
                entity_type,
                entity_id,
            } => {
                let _ = write!(
                    out,
                    "<{name}>{component}/{entity_type}/{entity_id}</{name}>"
                );
            }
        }
    }
}

/// Parsed XML2 DOM node produced by [`Xml2Decoder`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlNode {
    pub name: String,
    pub attrs: BTreeMap<String, String>,
    pub text: String,
    pub children: Vec<XmlNode>,
}

impl XmlNode {
    pub fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn child_text(&self, name: &str) -> Option<&str> {
        self.child(name).map(|c| c.text.as_str())
    }
}

/// General XML2 DOM parser for Blaze Redirector and REST XML payloads.
pub struct Xml2Decoder;

impl Xml2Decoder {
    pub fn parse(xml: &str) -> Result<XmlNode, RestError> {
        let mut s = xml.trim();
        if let Some(rest) = s.strip_prefix("<?xml") {
            let end = rest
                .find("?>")
                .ok_or_else(|| RestError::InvalidXml("unterminated <?xml declaration".into()))?;
            s = rest[end + 2..].trim();
        }
        let (node, _) = Self::parse_node(s)?;
        Ok(node)
    }

    fn parse_node(input: &str) -> Result<(XmlNode, &str), RestError> {
        let s = input.trim_start();
        if !s.starts_with('<') || s.starts_with("</") {
            return Err(RestError::InvalidXml("expected opening tag".into()));
        }
        let gt = s
            .find('>')
            .ok_or_else(|| RestError::InvalidXml("unterminated opening tag".into()))?;
        let tag_inner = &s[1..gt];
        let self_closing = tag_inner.ends_with('/');
        let tag_inner = tag_inner.strip_suffix('/').unwrap_or(tag_inner).trim();
        let mut parts = tag_inner.split_whitespace();
        let name = parts
            .next()
            .ok_or_else(|| RestError::InvalidXml("empty tag name".into()))?
            .to_string();
        let mut attrs = BTreeMap::new();
        let mut a = tag_inner[name.len()..].trim();
        while !a.is_empty() {
            if let Some(eq) = a.find('=') {
                let key = a[..eq].trim().to_string();
                let after_eq = a[eq + 1..].trim_start();
                let quote = after_eq.chars().next().unwrap_or('"');
                if quote == '"' || quote == '\'' {
                    let rest = &after_eq[1..];
                    if let Some(qend) = rest.find(quote) {
                        attrs.insert(key, xml_unescape(&rest[..qend]));
                        a = rest[qend + 1..].trim_start();
                        continue;
                    }
                }
            }
            break;
        }

        let mut cur = &s[gt + 1..];
        if self_closing {
            return Ok((
                XmlNode {
                    name,
                    attrs,
                    text: String::new(),
                    children: Vec::new(),
                },
                cur,
            ));
        }

        let mut text = String::new();
        let mut children = Vec::new();
        let close_tag = format!("</{name}>");
        loop {
            if cur.is_empty() {
                return Err(RestError::InvalidXml(format!("missing {close_tag}")));
            }
            if let Some(after) = cur.strip_prefix(&close_tag) {
                return Ok((
                    XmlNode {
                        name,
                        attrs,
                        text: xml_unescape(text.trim()),
                        children,
                    },
                    after,
                ));
            }
            if cur.starts_with("<!--") {
                let end = cur
                    .find("-->")
                    .ok_or_else(|| RestError::InvalidXml("unterminated comment".into()))?;
                cur = &cur[end + 3..];
            } else if cur.starts_with('<') && !cur.starts_with("</") {
                let (child, rest) = Self::parse_node(cur)?;
                children.push(child);
                cur = rest;
            } else if cur.starts_with("</") {
                return Err(RestError::InvalidXml(format!(
                    "mismatched closing tag while parsing <{name}>"
                )));
            } else if let Some(next_lt) = cur.find('<') {
                text.push_str(&cur[..next_lt]);
                cur = &cur[next_lt..];
            } else {
                return Err(RestError::InvalidXml(format!("missing {close_tag}")));
            }
        }
    }
}

/// Tag-based JSON encoder for arbitrary [`TdfStruct`] payloads.
pub struct JsonEncoder;

impl JsonEncoder {
    pub fn encode_struct(data: &TdfStruct) -> String {
        let mut out = String::from("{");
        for (idx, (tag, val)) in data.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            Self::write_escaped_str(&mut out, &tag.to_ascii_string());
            out.push(':');
            Self::write_value(&mut out, val);
        }
        out.push('}');
        out
    }

    fn write_escaped_str(out: &mut String, s: &str) {
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    let _ = write!(out, "\\u{:04x}", c as u32);
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }

    fn write_value(out: &mut String, val: &TdfValue) {
        match val {
            TdfValue::Int(v) | TdfValue::TimeValue(v) => {
                let _ = write!(out, "{v}");
            }
            TdfValue::Float(v) => {
                if v.is_finite() {
                    let _ = write!(out, "{v}");
                } else {
                    out.push('0');
                }
            }
            TdfValue::String(s) => Self::write_escaped_str(out, s),
            TdfValue::Blob(b) => Self::write_escaped_str(out, &base64::encode(b)),
            TdfValue::Struct(s) => out.push_str(&Self::encode_struct(s)),
            TdfValue::List { items, .. } => {
                out.push('[');
                for (i, el) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    Self::write_value(out, el);
                }
                out.push(']');
            }
            TdfValue::Map { entries, .. } => {
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let ks = match k {
                        TdfValue::String(s) => s.clone(),
                        TdfValue::Int(n) | TdfValue::TimeValue(n) => n.to_string(),
                        _ => String::new(),
                    };
                    Self::write_escaped_str(out, &ks);
                    out.push(':');
                    Self::write_value(out, v);
                }
                out.push('}');
            }
            TdfValue::Union { value, .. } => {
                if let Some(inner) = value {
                    out.push_str("{\"VALU\":");
                    Self::write_value(out, inner);
                    out.push('}');
                } else {
                    out.push_str("null");
                }
            }
            TdfValue::VariableTdf {
                present,
                tdf_id,
                value,
            } => {
                if *present {
                    let _ = write!(out, "{{\"tdfid\":{tdf_id},\"value\":");
                    match value {
                        Some(s) => out.push_str(&Self::encode_struct(s)),
                        None => out.push_str("{}"),
                    }
                    out.push('}');
                } else {
                    out.push_str("null");
                }
            }
            TdfValue::ObjectType {
                component,
                entity_type,
            } => {
                let _ = write!(out, "{{\"component\":{component},\"type\":{entity_type}}}");
            }
            TdfValue::ObjectId {
                component,
                entity_type,
                entity_id,
            } => {
                let _ = write!(
                    out,
                    "{{\"component\":{component},\"type\":{entity_type},\"id\":{entity_id}}}"
                );
            }
        }
    }
}

/// Parsed Blaze HTTP/REST request envelope (`X-BLAZE-METHOD`, `Content-Type`, query params, body).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestEnvelope {
    pub method: String,
    pub path: String,
    pub query: BTreeMap<String, String>,
    pub headers: BTreeMap<String, String>,
    pub content_type: Option<BlazeContentType>,
    pub blaze_method: Option<String>,
    pub body: Vec<u8>,
}

pub use crate::http::decode_http_chunked;

impl RestEnvelope {
    /// Parse an HTTP/1.x request into a [`RestEnvelope`] (handles `X-BLAZE-METHOD`,
    /// `Content-Type`, `Content-Length`, and `Transfer-Encoding: chunked`).
    pub fn parse_http_request(raw: &[u8]) -> Result<Self, RestError> {
        let Some((head, header_len)) = crate::http::parse_http_head(raw)? else {
            return Err(RestError::InvalidHttp("incomplete HTTP headers".into()));
        };
        let (path, query) = match head.target.split_once('?') {
            Some((p, q)) => (p.to_string(), parse_query_string(q)),
            None => (head.target.clone(), BTreeMap::new()),
        };

        let body_raw = &raw[header_len..];
        let body = if head.is_chunked() {
            decode_http_chunked(body_raw)?
        } else if let Some(len_res) = head.content_length() {
            let len = len_res?;
            if body_raw.len() < len {
                return Err(RestError::UnexpectedEof);
            }
            body_raw[..len].to_vec()
        } else {
            body_raw.to_vec()
        };

        let headers: BTreeMap<String, String> = head.headers.into_iter().collect();
        let content_type = headers
            .get("content-type")
            .and_then(|v| BlazeContentType::from_header(v));
        let blaze_method = headers.get("x-blaze-method").cloned();

        Ok(Self {
            method: head.method,
            path,
            query,
            headers,
            content_type,
            blaze_method,
            body,
        })
    }
}

/// Parse an `&`-delimited URL query string into an ordered map.
pub fn parse_query_string(q: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        match pair.split_once('=') {
            Some((k, v)) => {
                map.insert(k.to_string(), v.to_string());
            }
            None => {
                map.insert(pair.to_string(), String::new());
            }
        }
    }
    map
}

#[cfg(test)]
mod tests;
