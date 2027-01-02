use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Error, Result};
use std::io::{self, Write};

/// Maximum wire size in bytes, including the line terminator if present.
pub const MAX_LINE_BYTES: usize = 1024 * 1024;

fn too_long() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "NDJSON line exceeds 1 MiB")
}

// Bound serialization as it happens, not after building a potentially huge line.
struct Line(Vec<u8>);

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() >= MAX_LINE_BYTES - self.0.len() {
            return Err(too_long()); // reserve one byte for LF
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Serialize a compact JSON value with exactly one trailing LF.
pub fn encode_line<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let mut line = Line(Vec::new());
    serde_json::to_writer(&mut line, value)?;
    line.0.push(b'\n');
    Ok(line.0)
}

/// Decode one line, accepting LF, CRLF, or a delimiter already stripped by
/// the reader. Socket readers must also bound buffering before calling this.
pub fn decode_line<T: DeserializeOwned>(line: impl AsRef<[u8]>) -> Result<T> {
    let line = line.as_ref();
    if line.len() > MAX_LINE_BYTES {
        return Err(Error::io(too_long()));
    }
    let payload = line
        .strip_suffix(b"\r\n")
        .or_else(|| line.strip_suffix(b"\n"))
        .unwrap_or(line);
    if payload.contains(&b'\n') || payload.contains(&b'\r') {
        return Err(<Error as serde::de::Error>::custom("embedded line break"));
    }
    // Validate UTF-8 even in fields that serde would otherwise ignore.
    let text = std::str::from_utf8(payload).map_err(serde::de::Error::custom)?;
    serde_json::from_str(text)
}
