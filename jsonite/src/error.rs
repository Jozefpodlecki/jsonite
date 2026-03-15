//! error.rs

use std::fmt;

/// Result alias used across the crate.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),

    /// Input ended before a complete JSON value/token was read.
    Eof,

    /// Generic syntax problem.
    Syntax {
        message: &'static str,
    },

    /// A specific byte/token was expected but something else was found.
    Unexpected {
        expected: &'static str,
        found: String,
    },

    /// JSON string was malformed.
    InvalidString {
        message: &'static str,
    },

    /// JSON number was malformed or could not be converted.
    InvalidNumber {
        message: &'static str,
    },

    /// Invalid literal such as `truX`, `nul`, etc.
    InvalidLiteral {
        expected: &'static str,
    },

    /// Field required by a checked deserializer was not present.
    MissingField {
        name: &'static str,
    },

    /// Same field appeared more than once and checked mode rejects it.
    DuplicateField {
        name: &'static str,
    },

    /// Value type did not match what the decoder expected.
    TypeMismatch {
        expected: &'static str,
        found: &'static str,
    },

    /// Catch-all for custom validation/parsing messages.
    Message(String),
}

impl Error {
    #[inline]
    pub fn eof() -> Self {
        Self::Eof
    }

    #[inline]
    pub fn syntax(message: &'static str) -> Self {
        Self::Syntax { message }
    }

    #[inline]
    pub fn unexpected(expected: &'static str, found: impl Into<String>) -> Self {
        Self::Unexpected {
            expected,
            found: found.into(),
        }
    }

    #[inline]
    pub fn invalid_string(message: &'static str) -> Self {
        Self::InvalidString { message }
    }

    #[inline]
    pub fn invalid_number(message: &'static str) -> Self {
        Self::InvalidNumber { message }
    }

    #[inline]
    pub fn invalid_literal(expected: &'static str) -> Self {
        Self::InvalidLiteral { expected }
    }

    #[inline]
    pub fn missing(name: &'static str) -> Self {
        Self::MissingField { name }
    }

    #[inline]
    pub fn duplicate(name: &'static str) -> Self {
        Self::DuplicateField { name }
    }

    #[inline]
    pub fn type_mismatch(expected: &'static str, found: &'static str) -> Self {
        Self::TypeMismatch { expected, found }
    }

    #[inline]
    pub fn message(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }
}

impl From<std::io::Error> for Error {
    #[inline]
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "io error: {err}"),
            Error::Eof => write!(f, "unexpected end of input"),
            Error::Syntax { message } => write!(f, "json syntax error: {message}"),
            Error::Unexpected { expected, found } => {
                write!(f, "unexpected token: expected {expected}, found {found}")
            }
            Error::InvalidString { message } => write!(f, "invalid string: {message}"),
            Error::InvalidNumber { message } => write!(f, "invalid number: {message}"),
            Error::InvalidLiteral { expected } => {
                write!(f, "invalid literal, expected {expected}")
            }
            Error::MissingField { name } => write!(f, "missing required field `{name}`"),
            Error::DuplicateField { name } => write!(f, "duplicate field `{name}`"),
            Error::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected}, found {found}")
            }
            Error::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}