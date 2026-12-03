// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

use std::fmt;

/// What can go wrong when speaking.
#[derive(Debug)]
pub enum Error {
    /// The voice or language asked for is not offered by this synthesizer.
    Unsupported(String),
    /// The text has nothing to pronounce.
    EmptyText,
    /// Model files are missing, damaged or could not be fetched.
    Model(String),
    /// The model or the runtime failed.
    Backend(String),
    /// Reading or writing a file failed.
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unsupported(s) => write!(f, "unsupported: {s}"),
            Error::EmptyText => f.write_str("the text has nothing to pronounce"),
            Error::Model(s) => write!(f, "model: {s}"),
            Error::Backend(s) => write!(f, "backend: {s}"),
            Error::Io(e) => write!(f, "i/o: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
