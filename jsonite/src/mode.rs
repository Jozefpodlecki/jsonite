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
}

impl Mode for Checked {
    type Cursor<R: BufRead> = CheckedCursor<R>;
    type Output<T> = Result<T>;
}

impl Mode for Unchecked {
    type Cursor<R: BufRead> = UncheckedCursor<R>;
    type Output<T> = T;
}