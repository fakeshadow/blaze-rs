//! Sans-IO HTTP/1.x request head parser, chunked body decoder, and response formatter backed by
//! [`httparse`].
//!
//! Shared between [`crate::rest`] and `blaze-runtime`'s Redirector, QoS, and Demangler listeners
//! so HTTP wire parsing lives in one place.

use crate::rest::RestError;

const MAX_HTTP_HEADERS: usize = 64;

/// Parsed HTTP/1.x request head (method, request target, lowercased headers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHead {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
}

impl HttpHead {
    /// Return the first header value matching ASCII lowercase `name_lower`.
    pub fn header(&self, name_lower: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name_lower)
            .map(|(_, v)| v.as_str())
    }

    /// Iterate over all header values matching ASCII lowercase `name_lower`.
    pub fn headers_named<'a>(&'a self, name_lower: &'a str) -> impl Iterator<Item = &'a str> {
        self.headers
            .iter()
            .filter(move |(k, _)| k == name_lower)
            .map(|(_, v)| v.as_str())
    }

    /// Returns `true` if `Transfer-Encoding` specifies `chunked`.
    pub fn is_chunked(&self) -> bool {
        self.header("transfer-encoding")
            .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"))
    }

    /// Parse `Content-Length` if present.
    pub fn content_length(&self) -> Option<Result<usize, RestError>> {
        self.header("content-length").map(|v| {
            v.parse::<usize>()
                .map_err(|_| RestError::InvalidHttp("invalid Content-Length".into()))
        })
    }
}

/// Parse an HTTP/1.x request head from `raw` using [`httparse`].
///
/// Returns `Ok(None)` when `raw` does not yet contain a complete header block, or
/// `Ok(Some((head, header_len)))` once complete.
pub fn parse_http_head(raw: &[u8]) -> Result<Option<(HttpHead, usize)>, RestError> {
    let mut header_slots = [httparse::EMPTY_HEADER; MAX_HTTP_HEADERS];
    let mut req = httparse::Request::new(&mut header_slots);
    match req.parse(raw) {
        Ok(httparse::Status::Partial) => Ok(None),
        Ok(httparse::Status::Complete(header_len)) => {
            let method = req
                .method
                .ok_or_else(|| RestError::InvalidHttp("missing HTTP method".into()))?
                .to_owned();
            let target = req
                .path
                .ok_or_else(|| RestError::InvalidHttp("missing HTTP path".into()))?
                .to_owned();
            let headers = req
                .headers
                .iter()
                .map(|h| {
                    (
                        h.name.trim().to_ascii_lowercase(),
                        String::from_utf8_lossy(h.value).trim().to_owned(),
                    )
                })
                .collect();
            Ok(Some((
                HttpHead {
                    method,
                    target,
                    headers,
                },
                header_len,
            )))
        }
        Err(e) => Err(RestError::InvalidHttp(format!(
            "invalid HTTP/1.x request: {e}"
        ))),
    }
}

/// Decode an HTTP/1.1 `Transfer-Encoding: chunked` body.
///
/// Returns [`RestError::UnexpectedEof`] when more bytes are required to complete a valid chunk
/// sequence, and [`RestError::InvalidHttp`] / [`RestError::InvalidUtf8`] on malformed chunk syntax.
pub fn decode_http_chunked(mut data: &[u8]) -> Result<Vec<u8>, RestError> {
    const MAX_CHUNK_SIZE_LINE_BYTES: usize = 1024;
    let mut out = Vec::new();
    loop {
        let Some(crlf) = data.windows(2).position(|w| w == b"\r\n") else {
            return if data.len() > MAX_CHUNK_SIZE_LINE_BYTES {
                Err(RestError::InvalidHttp("chunk size line too long".into()))
            } else {
                Err(RestError::UnexpectedEof)
            };
        };
        let size_str = std::str::from_utf8(&data[..crlf])
            .map_err(|_| RestError::InvalidUtf8)?
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        let size = usize::from_str_radix(size_str, 16)
            .map_err(|_| RestError::InvalidHttp("invalid hex chunk size".into()))?;
        data = &data[crlf + 2..];
        if size == 0 {
            if data.starts_with(b"\r\n") || data.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
            return Err(RestError::UnexpectedEof);
        }
        let needed = size
            .checked_add(2)
            .ok_or_else(|| RestError::InvalidHttp("chunk size overflow".into()))?;
        if data.len() < needed {
            return Err(RestError::UnexpectedEof);
        }
        if &data[size..needed] != b"\r\n" {
            return Err(RestError::InvalidHttp(
                "missing CRLF after chunk payload".into(),
            ));
        }
        out.extend_from_slice(&data[..size]);
        data = &data[needed..];
    }
    Ok(out)
}

/// Format a `Connection: close` HTTP/1.1 response with `Content-Type` and `Content-Length`.
pub fn format_http_response(
    status_code: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> Vec<u8> {
    let mut response = format!(
        "HTTP/1.1 {status_code} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         \r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(body);
    response
}

#[cfg(test)]
mod tests;
