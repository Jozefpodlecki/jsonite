use std::io::BufRead;

use crate::{ArrayStreamDeserialize, CheckedCursor, Mode};

pub struct NestedArrayStream<'a, R: BufRead, T, M>
where
    T: ArrayStreamDeserialize<M>,
    M: Mode,
{
    cursor: &'a mut CheckedCursor<R>,
    _phantom: std::marker::PhantomData<(T, M)>,
}