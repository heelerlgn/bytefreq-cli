//! Error type shared by the CLI and the table builder.

use std::fmt;
use std::io;

/// Everything that can go wrong while reading or parsing input.
#[derive(Debug)]
pub enum BfreqError {
    /// Reading the target file failed.
    Io { path: String, source: io::Error },
    /// The file exists but holds no bytes at all.
    EmptyInput { path: String },
    /// `--top` was given a value that is not a positive integer.
    InvalidTop(String),
    /// A flag was passed that the CLI does not know.
    UnknownFlag(String),
    /// No input path was supplied.
    MissingInput,
}

impl BfreqError {
    /// Process exit code associated with this failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            BfreqError::Io { .. } | BfreqError::EmptyInput { .. } => 1,
            BfreqError::InvalidTop(_) | BfreqError::UnknownFlag(_) | BfreqError::MissingInput => 2,
        }
    }
}

impl fmt::Display for BfreqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BfreqError::Io { path, source } => write!(f, "cannot read {path}: {source}"),
            BfreqError::EmptyInput { path } => write!(f, "{path} is empty, nothing to count"),
            BfreqError::InvalidTop(value) => {
                write!(f, "--top expects a positive integer, got {value:?}")
            }
            BfreqError::UnknownFlag(flag) => write!(f, "unknown flag {flag}"),
            BfreqError::MissingInput => write!(f, "no input file given"),
        }
    }
}

impl std::error::Error for BfreqError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BfreqError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
