//! Byte histogram and Shannon entropy over a raw byte stream.

use std::io::Read;

use crate::error::BfreqError;

/// Number of possible byte values.
pub const ALPHABET: usize = 256;

/// Counts of each byte value seen in a stream, plus the running total.
#[derive(Debug, Clone)]
pub struct ByteTable {
    counts: [u64; ALPHABET],
    total: u64,
}

impl Default for ByteTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ByteTable {
    /// An empty table with every counter at zero.
    pub fn new() -> Self {
        ByteTable { counts: [0; ALPHABET], total: 0 }
    }

    /// Build a table from an in-memory slice.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let mut table = ByteTable::new();
        table.absorb(bytes);
        table
    }

    fn absorb(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.counts[byte as usize] += 1;
        }
        self.total += bytes.len() as u64;
    }

    /// Drain a reader in 64 KiB chunks, tagging I/O failures with `path`.
    pub fn from_reader<R: Read>(reader: &mut R, path: &str) -> Result<Self, BfreqError> {
        let mut table = ByteTable::new();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let read = reader
                .read(&mut buf)
                .map_err(|source| BfreqError::Io { path: path.to_string(), source })?;
            if read == 0 {
                break;
            }
            table.absorb(&buf[..read]);
        }
        if table.total == 0 {
            return Err(BfreqError::EmptyInput { path: path.to_string() });
        }
        Ok(table)
    }

    /// Total number of bytes counted.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// Count recorded for a single byte value.
    pub fn count(&self, byte: u8) -> u64 {
        self.counts[byte as usize]
    }

    /// How many distinct byte values were present.
    pub fn distinct(&self) -> usize {
        self.counts.iter().filter(|&&count| count > 0).count()
    }

    /// Shannon entropy in bits per byte.
    pub fn entropy(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        let total = self.total as f64;
        self.counts
            .iter()
            .filter(|&&count| count > 0)
            .map(|&count| {
                let p = count as f64 / total;
                -p * p.log2()
            })
            .sum()
    }

    /// Share of the input taken by one byte value, in `0.0..=1.0`.
    pub fn frequency(&self, byte: u8) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.counts[byte as usize] as f64 / self.total as f64
        }
    }

    /// The `n` most frequent values; ties break by ascending byte value.
    pub fn top(&self, n: usize) -> Vec<(u8, u64)> {
        let mut rows: Vec<(u8, u64)> = self
            .counts
            .iter()
            .enumerate()
            .filter(|(_, &count)| count > 0)
            .map(|(index, &count)| (index as u8, count))
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rows.truncate(n);
        rows
    }
}

/// Printable stand-in for a byte value: ASCII glyphs pass through, rest dots.
pub fn glyph(byte: u8) -> char {
    match byte {
        0x20..=0x7e => byte as char,
        _ => '.',
    }
}

/// Build the full report: summary lines followed by the top-N table.
pub fn render(table: &ByteTable, top: usize, path: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("file: {path}\n"));
    out.push_str(&format!("bytes: {}\n", table.total()));
    out.push_str(&format!("distinct: {}\n", table.distinct()));
    out.push_str(&format!("entropy: {:.4} bits/byte\n", table.entropy()));
    out.push_str("\n  byte  dec  char   count   share\n");
    for (byte, count) in table.top(top) {
        out.push_str(&format!(
            "  0x{byte:02x}  {byte:>3}  {:>4}  {count:>6}  {:>6.2}%\n",
            glyph(byte),
            table.frequency(byte) * 100.0
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_bytes_hit_eight_bits() {
        let all: Vec<u8> = (0..=255u8).collect();
        let table = ByteTable::from_bytes(&all);
        assert_eq!(table.distinct(), 256);
        assert!((table.entropy() - 8.0).abs() < 1e-9);
    }

    #[test]
    fn single_value_has_no_entropy() {
        let table = ByteTable::from_bytes(&[7u8; 512]);
        assert_eq!(table.total(), 512);
        assert_eq!(table.entropy(), 0.0);
    }

    #[test]
    fn top_sorts_by_count_then_value() {
        let table = ByteTable::from_bytes(&[3, 3, 1, 2, 2, 3]);
        assert_eq!(table.top(2), vec![(3, 3), (2, 2)]);
    }

    #[test]
    fn empty_reader_is_an_error() {
        let mut cursor = std::io::Cursor::new(Vec::new());
        let err = ByteTable::from_reader(&mut cursor, "empty.bin").unwrap_err();
        assert_eq!(err.exit_code(), 1);
    }
}
