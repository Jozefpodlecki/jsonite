use crate::{ArrayStreamDeserialize, Checked, DeserializeIterator, Mode, Unchecked};

#[derive(Debug)]
pub struct JsonI8(pub i8);

#[derive(Debug)]
pub struct JsonI16(pub i16);

#[derive(Debug)]
pub struct JsonI32(pub i32);

#[derive(Debug)]
pub struct JsonI64(pub i64);

#[derive(Debug)]
pub struct JsonU8(pub u8);

#[derive(Debug)]
pub struct JsonU16(pub u16);

#[derive(Debug)]
pub struct JsonU32(pub u32);

#[derive(Debug)]
pub struct JsonU64(pub u64);

#[derive(Debug)]
pub struct JsonF32(pub f32);

#[derive(Debug)]
pub struct JsonF64(pub f64);

#[derive(Debug)]
pub struct JsonString(pub String);

#[derive(Debug)]
pub struct JsonBool(pub bool);

#[derive(Debug)]
pub struct JsonOption<T>(pub Option<T>);

macro_rules! impl_json_primitive {
    ($ty:ident, $inner:ty, $read_fn:ident) => {
        impl ArrayStreamDeserialize<Checked> for $ty {
            fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
            where
                I: DeserializeIterator<Mode = Checked>,
            {
                Ok($ty(it.$read_fn()?))
            }
        }

        impl ArrayStreamDeserialize<Unchecked> for $ty {
            fn deserialize<I>(it: &mut I) -> <Unchecked as Mode>::Output<Self>
            where
                I: DeserializeIterator<Mode = Unchecked>,
            {
                $ty(it.$read_fn())
            }
        }
    };
}

impl_json_primitive!(JsonU8, u8, read_u8);
impl_json_primitive!(JsonU16, u16, read_u16);
impl_json_primitive!(JsonU32, u32, read_u32);
impl_json_primitive!(JsonU64, u64, read_u64);
impl_json_primitive!(JsonI8, i8, read_i8);
impl_json_primitive!(JsonI16, i16, read_i16);
impl_json_primitive!(JsonI32, i32, read_i32);
impl_json_primitive!(JsonI64, i64, read_i64);
impl_json_primitive!(JsonF32, f32, read_f32);
impl_json_primitive!(JsonF64, f64, read_f64);
impl_json_primitive!(JsonBool, bool, read_bool);
impl_json_primitive!(JsonString, String, read_string);

impl<T: ArrayStreamDeserialize<Checked>> ArrayStreamDeserialize<Checked> for JsonOption<T> {
    fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
    where
        I: DeserializeIterator<Mode = Checked> {
         if it.next_is_null()? {
            it.read_null()?;
            Ok(JsonOption(None))
        } else {
            let inner = T::deserialize(it)?;
            Ok(JsonOption(Some(inner)))
        }
    }
}

impl<T: ArrayStreamDeserialize<Unchecked>> ArrayStreamDeserialize<Unchecked> for JsonOption<T> {
    fn deserialize<I>(it: &mut I) -> <Unchecked as Mode>::Output<Self>
    where
        I: DeserializeIterator<Mode = Unchecked> {
        if it.next_is_null() {
            it.read_null();
            JsonOption(None)
        } else {
            let inner = T::deserialize(it);
            JsonOption(Some(inner))
        }
    }
}