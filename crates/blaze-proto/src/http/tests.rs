use super::*;

#[test]
fn parse_http_head_handles_partial_complete_repeated_and_invalid() {
    assert_eq!(
        parse_http_head(b"GET /ping HTTP/1.1\r\nHost: x").unwrap(),
        None
    );

    let raw = b"POST /redirector/getServerInstance HTTP/1.1\r\n\
                Host: example.invalid\r\n\
                Cookie: a=1\r\n\
                Cookie: sessionID=42\r\n\
                Content-Length: 4\r\n\
                \r\nbody";
    let (head, header_len) = parse_http_head(raw).unwrap().expect("complete head");
    assert_eq!(head.method, "POST");
    assert_eq!(head.target, "/redirector/getServerInstance");
    assert_eq!(head.header("host"), Some("example.invalid"));
    assert_eq!(
        head.headers_named("cookie").collect::<Vec<_>>(),
        vec!["a=1", "sessionID=42"]
    );
    assert_eq!(head.content_length().transpose().unwrap(), Some(4));
    assert!(!head.is_chunked());
    assert_eq!(&raw[header_len..], b"body");

    let chunked_raw = b"POST /x HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n";
    let (chunked_head, _) = parse_http_head(chunked_raw).unwrap().unwrap();
    assert!(chunked_head.is_chunked());

    assert!(parse_http_head(&[0x16, 0x03, 0x00, 0x00, 0x01, 0x00]).is_err());
}

#[test]
fn decode_chunked_and_format_response_roundtrip() {
    let decoded = decode_http_chunked(b"5\r\nhello\r\n6;ext=1\r\n world\r\n0\r\n\r\n").unwrap();
    assert_eq!(decoded, b"hello world");
    assert!(decode_http_chunked(b"zz\r\n").is_err());
    assert!(matches!(
        decode_http_chunked(b"5\r\nhi"),
        Err(RestError::UnexpectedEof)
    ));
    // Overflowing chunk size must return InvalidHttp instead of panicking on `size + 2`.
    assert!(matches!(
        decode_http_chunked(b"ffffffffffffffff\r\n"),
        Err(RestError::InvalidHttp(_))
    ));
    assert!(matches!(
        decode_http_chunked(b"fffffffffffffffe\r\n"),
        Err(RestError::InvalidHttp(_))
    ));
    // Missing CRLF after chunk payload is malformed; incomplete terminal 0-chunk is UnexpectedEof.
    assert!(matches!(
        decode_http_chunked(b"5\r\nhelloXX"),
        Err(RestError::InvalidHttp(_))
    ));
    assert!(matches!(
        decode_http_chunked(b"0\r\n"),
        Err(RestError::UnexpectedEof)
    ));

    let resp = format_http_response(200, "OK", "text/plain", b"pong");
    let text = String::from_utf8(resp).unwrap();
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(text.contains("Content-Type: text/plain\r\n"));
    assert!(text.contains("Content-Length: 4\r\n"));
    assert!(text.ends_with("\r\n\r\npong"));
}
