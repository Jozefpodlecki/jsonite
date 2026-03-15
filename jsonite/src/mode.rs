use std::io::BufRead;

use crate::{error::Result, CheckedCursor, Error, UncheckedCursor};

/// Marker type enabling fallible parsing.
#[derive(Debug, Clone, Copy)]
pub struct Checked;

/// Marker type enabling infallible parsing.
/// Intended for trusted or pre-validated JSON.
#[derive(Debug, Clone, Copy)]
pub struct Unchecked;

/// Trait implemented by parsing modes.
///
/// Maps a value `T` to either:
/// - `Result<T>` for checked parsing
/// - `T` for unchecked parsing
pub trait Mode {
    /// The associated cursor type for this mode.
    type Cursor<R: BufRead>;

    /// The output type for operations.
    type Output<T>;

    /// Wrap a successful value into the output type.
    fn wrap<T>(value: T) -> Self::Output<T>;

    /// Wrap an error into the output type.
    fn error<T>(e: Error) -> Self::Output<T>;
}

impl Mode for Checked {
    type Cursor<R: BufRead> = CheckedCursor<R>;
    type Output<T> = Result<T>;

    fn wrap<T>(value: T) -> Self::Output<T> { Ok(value) }
    fn error<T>(err: Error) -> Self::Output<T> { Err(err) }
}

impl Mode for Unchecked {
    type Cursor<R: BufRead> = UncheckedCursor<R>;
    type Output<T> = T;

    fn wrap<T>(value: T) -> Self::Output<T> { value }
    fn error<T>(err: Error) -> Self::Output<T> { panic!("{}", err) }
}