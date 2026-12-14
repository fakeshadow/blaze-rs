//! Thin Tokio async HTTP/1.x I/O adapter over [`blaze_proto::http`].

use std::fmt;
use std::io;
use std::time::Duration;

use blaze_proto::RestError;
use blaze_proto::http::{HttpHead, decode_http_chunked, format_http_response, parse_http_head};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::time::timeout;

use crate::util::write_all_flush_timeout;

/// Parsed HTTP/1.x request head and optional decoded body.
#[derive(Debug, Clone)]
pub(crate) struct HttpRequest {
    pub head: HttpHead,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn header(&self, name_lower: &str) -> Option<&str> {
        self.head.header(name_lower)
    }
}

/// Categorized errors returned by [`read_http_request`].
#[derive(Debug)]
pub(crate) enum HttpReadError {
    BadRequest(String),
    PayloadTooLarge,
    Timeout,
    Io(io::Error),
}

impl fmt::Display for HttpReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadRequest(msg) => write!(f, "malformed HTTP request: {msg}"),
            Self::PayloadTooLarge => f.write_str("HTTP request exceeds maximum size"),
            Self::Timeout => f.write_str("HTTP read timeout"),
            Self::Io(err) => err.fmt(f),
        }
    }
}

/// Read an HTTP/1.x request (with optional `buf` prefix already read from `stream`) bounded by
/// `max_bytes` and `io_timeout`.
pub(crate) async fn read_http_request<S: AsyncRead + Unpin>(
    stream: &mut S,
    mut buf: Vec<u8>,
    max_bytes: usize,
    read_body: bool,
    io_timeout: Duration,
) -> Result<Option<HttpRequest>, HttpReadError> {
    timeout(io_timeout, async {
        let (head, header_len) = loop {
            match parse_http_head(&buf) {
                Ok(Some(parsed)) => break parsed,
                Ok(None) => {}
                Err(e) => return Err(HttpReadError::BadRequest(e.to_string())),
            }
            if buf.len() >= max_bytes {
                return Err(HttpReadError::PayloadTooLarge);
            }
            let mut chunk = [0u8; 4096];
            let to_read = (max_bytes - buf.len()).min(chunk.len());
            let n = stream
                .read(&mut chunk[..to_read])
                .await
                .map_err(HttpReadError::Io)?;
            if n == 0 {
                return if buf.is_empty() {
                    Ok(None)
                } else {
                    Err(HttpReadError::BadRequest(
                        "EOF before HTTP headers completed".into(),
                    ))
                };
            }
            buf.extend_from_slice(&chunk[..n]);
        };

        if !read_body {
            return Ok(Some(HttpRequest {
                head,
                body: Vec::new(),
            }));
        }

        let body = if head.is_chunked() {
            loop {
                match decode_http_chunked(&buf[header_len..]) {
                    Ok(decoded) => break decoded,
                    Err(RestError::UnexpectedEof) => {
                        if buf.len() >= max_bytes {
                            return Err(HttpReadError::PayloadTooLarge);
                        }
                        let mut chunk = [0u8; 4096];
                        let to_read = (max_bytes - buf.len()).min(chunk.len());
                        let n = stream
                            .read(&mut chunk[..to_read])
                            .await
                            .map_err(HttpReadError::Io)?;
                        if n == 0 {
                            return Err(HttpReadError::BadRequest(
                                "truncated chunked HTTP body".into(),
                            ));
                        }
                        buf.extend_from_slice(&chunk[..n]);
                    }
                    Err(e) => return Err(HttpReadError::BadRequest(e.to_string())),
                }
            }
        } else {
            let content_length = match head.content_length() {
                None => 0,
                Some(Ok(len)) => len,
                Some(Err(e)) => return Err(HttpReadError::BadRequest(e.to_string())),
            };
            let Some(target_len) = header_len.checked_add(content_length) else {
                return Err(HttpReadError::PayloadTooLarge);
            };
            if target_len > max_bytes {
                return Err(HttpReadError::PayloadTooLarge);
            }
            while buf.len() < target_len {
                let mut chunk = [0u8; 4096];
                let to_read = (target_len - buf.len()).min(chunk.len());
                let n = stream
                    .read(&mut chunk[..to_read])
                    .await
                    .map_err(HttpReadError::Io)?;
                if n == 0 {
                    return Err(HttpReadError::BadRequest("truncated HTTP body".into()));
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            buf[header_len..target_len].to_vec()
        };

        Ok(Some(HttpRequest { head, body }))
    })
    .await
    .map_err(|_| HttpReadError::Timeout)?
}

/// Write a `Connection: close` HTTP/1.1 response with `Content-Type` and `Content-Length`.
pub(crate) async fn write_http_response<S: AsyncWrite + Unpin>(
    stream: &mut S,
    status_code: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
    io_timeout: Duration,
    timeout_msg: &'static str,
) -> io::Result<()> {
    let response = format_http_response(status_code, reason, content_type, body);
    write_all_flush_timeout(stream, &response, io_timeout, timeout_msg).await
}
