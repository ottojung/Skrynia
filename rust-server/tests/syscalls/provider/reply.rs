use super::Discovery;
use std::io::Write;

pub(super) fn write(
    socket: &mut std::net::TcpStream,
    discovery: &Discovery,
    status: u16,
    body: &[u8],
    kind: &str,
) -> std::io::Result<()> {
    let mut head = format!("HTTP/1.1 {status} OK\r\nContent-Type: {kind}\r\n");
    for header in &discovery.response_headers {
        head.push_str(header);
        head.push_str("\r\n");
    }
    if let Some(trailers) = &discovery.response_trailers {
        head.push_str("Transfer-Encoding: chunked\r\n\r\n");
        socket.write_all(head.as_bytes())?;
        if !body.is_empty() {
            write!(socket, "{:x}", body.len())?;
            if let Some(extension) = &discovery.response_chunk_extension {
                write!(socket, ";{extension}")?;
            }
            socket.write_all(b"\r\n")?;
            socket.write_all(body)?;
            socket.write_all(b"\r\n")?;
        }
        socket.write_all(b"0\r\n")?;
        for trailer in trailers {
            socket.write_all(trailer.as_bytes())?;
            socket.write_all(b"\r\n")?;
        }
        socket.write_all(b"\r\n")?;
    } else {
        write!(
            socket,
            "{head}Content-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )?;
        socket.write_all(body)?;
    }
    Ok(())
}
