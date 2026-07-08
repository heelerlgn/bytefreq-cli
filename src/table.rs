//! Byte histogram over a raw byte stream.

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
}
