use serde::de::DeserializeOwned;
use std::{
    fs::File,
    io::{self, BufReader, Read},
    path::Path,
};

/// Count the compact JSON bytes while forwarding the original input to serde.
/// A string can span buffers and can contain whitespace and escaped quotes.
struct CheckpointReader {
    file: File,
    remaining: usize,
    quoted: bool,
    escaped: bool,
}

impl Read for CheckpointReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(buf)?;
        for &byte in &buf[..n] {
            match byte {
                _ if self.escaped => self.escaped = false,
                b'\\' if self.quoted => self.escaped = true,
                b'"' => self.quoted = !self.quoted,
                b' ' | b'\n' | b'\r' | b'\t' if !self.quoted => continue,
                _ => {}
            }
            self.remaining = self.remaining.checked_sub(1).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "checkpoint exceeds its input size limit",
                )
            })?;
        }
        Ok(n)
    }
}

pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    // Allow the 64 MiB retained trial budget plus the checkpoint envelope.
    read_with_limit(path, 65 * 1024 * 1024)
}

pub(crate) fn read_with_limit<T: DeserializeOwned>(path: &Path, limit: usize) -> Result<T, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // Bound disk reads separately from the compact payload. The CLI writes
    // indented reports, so copying a checkpoint adds formatting at every level.
    let mut input = CheckpointReader {
        file,
        remaining: limit,
        quoted: false,
        escaped: false,
    }
    .take(4 * limit as u64 + 1);
    let result = serde_json::from_reader(BufReader::new(&mut input));
    if input.limit() == 0 {
        return Err(format!("{} exceeds its input size limit", path.display()));
    }
    result.map_err(|e| format!("{}: {e}", path.display()))
}
