use std::fmt;

/// Result alias used across the crate.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),

    Eof,

    Syntax {
        message: &'static str,
    },

    Unexpected {
        expected: &'static str,
        found: String,
    },

    InvalidString {
        message: &'static str,
    },

    InvalidNumber {
        message: &'static str,
    },

    NumberOverflow {
        value: String,
        kind: &'static str,
    },

    NumberUnderflow {
        value: String,
        kind: &'static str,
    },

    InvalidLiteral {
        expected: &'static str,
    },

    MissingField {
        name: &'static str,
    },

    DuplicateField {
        name: &'static str,
    },

    TypeMismatch {
        expected: &'static str,
        found: &'static str,
    },

    Message(String),
}

impl Error {
    #[inline] pub fn eof() -> Self { Self::Eof }
    #[inline] pub fn syntax(message: &'static str) -> Self { Self::Syntax { message } }
    #[inline] pub fn unexpected(expected: &'static str, found: impl Into<String>) -> Self {
        Self::Unexpected { expected, found: found.into() }
    }
    #[inline] pub fn invalid_string(message: &'static str) -> Self { Self::InvalidString { message } }
    #[inline] pub fn invalid_number(message: &'static str) -> Self { Self::InvalidNumber { message } }
    #[inline] pub fn invalid_literal(expected: &'static str) -> Self { Self::InvalidLiteral { expected } }
    #[inline] pub fn missing(name: &'static str) -> Self { Self::MissingField { name } }
    #[inline] pub fn duplicate(name: &'static str) -> Self { Self::DuplicateField { name } }
    #[inline] pub fn type_mismatch(expected: &'static str, found: &'static str) -> Self {
        Self::TypeMismatch { expected, found }
    }
    #[inline] pub fn message(message: impl Into<String>) -> Self { Self::Message(message.into()) }
    #[inline] pub fn number_overflow(value: impl Into<String>, kind: &'static str) -> Self {
        Self::NumberOverflow { value: value.into(), kind }
    }
    #[inline] pub fn number_underflow(value: impl Into<String>, kind: &'static str) -> Self {
        Self::NumberUnderflow { value: value.into(), kind }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self { Self::Io(err) }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "io error: {err}"),
            Error::Eof => write!(f, "unexpected end of input"),
            Error::Syntax { message } => write!(f, "json syntax error: {message}"),
            Error::Unexpected { expected, found } => write!(f, "unexpected token: expected {expected}, found {found}"),
            Error::InvalidString { message } => write!(f, "invalid string: {message}"),
            Error::InvalidNumber { message } => write!(f, "invalid number: {message}"),
            Error::NumberOverflow { value, kind } => write!(f, "number overflow: value `{value}` does not fit into type `{kind}`"),
            Error::NumberUnderflow { value, kind } => write!(f, "number underflow: value `{value}` cannot be negated into type `{kind}`"),
            Error::InvalidLiteral { expected } => write!(f, "invalid literal, expected {expected}"),
            Error::MissingField { name } => write!(f, "missing required field `{name}`"),
            Error::DuplicateField { name } => write!(f, "duplicate field `{name}`"),
            Error::TypeMismatch { expected, found } => write!(f, "type mismatch: expected {expected}, found {found}"),
            Error::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}