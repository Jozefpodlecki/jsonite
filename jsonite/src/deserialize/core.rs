use std::io::BufRead;

use crate::Mode;

pub trait DeserializeIterator {
    type Mode: Mode;
    type Reader: BufRead;

    fn begin_object(&mut self) -> <Self::Mode as Mode>::Output<()>;
    fn end_object(&mut self) -> <Self::Mode as Mode>::Output<()>;
    fn next_is_null(&mut self) -> <Self::Mode as Mode>::Output<bool>;
    fn read_null(&mut self) -> <Self::Mode as Mode>::Output<()>;
    fn read<T>(&mut self) -> <Self::Mode as Mode>::Output<T> where T: ArrayStreamDeserialize<Self::Mode>;

    fn read_i8(&mut self) -> <Self::Mode as Mode>::Output<i8>;
    fn read_i16(&mut self) -> <Self::Mode as Mode>::Output<i16>;
    fn read_i32(&mut self) -> <Self::Mode as Mode>::Output<i32>;
    fn read_i64(&mut self) -> <Self::Mode as Mode>::Output<i64>;
    fn read_u8(&mut self) -> <Self::Mode as Mode>::Output<u8>;
    fn read_u16(&mut self) -> <Self::Mode as Mode>::Output<u16>;
    fn read_u32(&mut self) -> <Self::Mode as Mode>::Output<u32>;
    fn read_u64(&mut self) -> <Self::Mode as Mode>::Output<u64>;
    fn read_f32(&mut self) -> <Self::Mode as Mode>::Output<f32>;
    fn read_f64(&mut self) -> <Self::Mode as Mode>::Output<f64>;
    fn read_bool(&mut self) -> <Self::Mode as Mode>::Output<bool>;
    fn read_string(&mut self) -> <Self::Mode as Mode>::Output<String>;
    fn read_field_name(&mut self) -> <Self::Mode as Mode>::Output<String>;
    fn skip_field_name(&mut self) -> <Self::Mode as Mode>::Output<()>;

    fn read_object<T>(&mut self) -> <Self::Mode as Mode>::Output<T>
    where T: ArrayStreamDeserialize<Self::Mode>;

    fn read_array<T>(&mut self) -> <Self::Mode as Mode>::Output<Vec<T>>
    where T: ArrayStreamDeserialize<Self::Mode>;

    fn read_optional_object<T>(&mut self) -> <Self::Mode as Mode>::Output<Option<T>>
    where T: ArrayStreamDeserialize<Self::Mode>;
}

/// Trait implemented by types that can be deserialized from a JSON value
/// using the streaming array deserializer.
///
/// The mode `M` determines whether parsing is fallible (`Checked`) or
/// infallible/panic-on-error (`Unchecked`).
pub trait ArrayStreamDeserialize<M: Mode>: Sized {
    fn deserialize<I>(it: &mut I) -> M::Output<Self>
    where
        I: DeserializeIterator<Mode = M>;
}