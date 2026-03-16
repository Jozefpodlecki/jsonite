use std::io::BufRead;

use crate::*;

impl<'a, R: BufRead> DeserializeIterator
    for ArrayStreamDeserializeIteratorChecked<'a, R>
{
    type Mode = Checked;
    type Reader = R;

    fn read_i8(&mut self) -> <Self::Mode as Mode>::Output<i8> {
        self.cursor.read_i8()
    }

    fn read_i16(&mut self) -> <Self::Mode as Mode>::Output<i16> {
        self.cursor.read_i16()
    }

    fn read_i32(&mut self) -> <Self::Mode as Mode>::Output<i32> {
        self.cursor.read_i32()
    }

    fn read_i64(&mut self) -> <Self::Mode as Mode>::Output<i64> {
        self.cursor.read_i64()
    }

    fn read_u8(&mut self) -> <Self::Mode as Mode>::Output<u8> {
        self.cursor.read_u8()
    }

    fn read_u16(&mut self) -> <Self::Mode as Mode>::Output<u16> {
        self.cursor.read_u16()
    }

    fn read_u32(&mut self) -> <Self::Mode as Mode>::Output<u32> {
        self.cursor.read_u32()
    }

    fn read_u64(&mut self) -> <Self::Mode as Mode>::Output<u64> {
        self.cursor.read_u64()
    }
    
    fn read_f32(&mut self) -> <Self::Mode as Mode>::Output<f32> {
        self.cursor.read_f32()
    }

    fn read_f64(&mut self) -> <Self::Mode as Mode>::Output<f64> {
        self.cursor.read_f64()
    }
    
    fn read_string(&mut self) -> <Self::Mode as Mode>::Output<String> {
        self.cursor.read_string()
    }

    fn read_bool(&mut self) -> <Self::Mode as Mode>::Output<bool> {
        self.cursor.read_bool()
    }
    
    fn read_object<T>(&mut self) -> <Self::Mode as Mode>::Output<T>
    where T: ArrayStreamDeserialize<Self::Mode> {
        T::deserialize(self)
    }
    
    fn read_array<T>(&mut self) -> <Self::Mode as Mode>::Output<Vec<T>>
    where T: ArrayStreamDeserialize<Self::Mode> {
        let mut vec = Vec::new();

        self.cursor.begin_array()?;

        while !self.cursor.array_finished()? {
            let item = T::deserialize(self)?;
            vec.push(item);
            self.cursor.consume_comma()?;
        }

        self.cursor.end_array()?;

        Ok(vec)
    }
    
    fn read_optional_object<T>(&mut self) -> <Self::Mode as Mode>::Output<Option<T>>
    where T: ArrayStreamDeserialize<Self::Mode> {
        if self.cursor.next_is_null()? {
            self.cursor.read_null()?;
            Ok(None)
        } else {
            Ok(Some(T::deserialize(self)?))
        }
    }
    
    fn begin_object(&mut self) -> <Self::Mode as Mode>::Output<()> {
        self.cursor.begin_object()
    }
    
    fn end_object(&mut self) -> <Self::Mode as Mode>::Output<()> {
        self.cursor.end_object()
    }
    
    fn read_field_name(&mut self) -> <Self::Mode as Mode>::Output<String> {
        self.cursor.read_field_name()
    }
    
    fn skip_field_name(&mut self) -> <Self::Mode as Mode>::Output<()> {
        self.cursor.skip_field_name()
    }
    
    fn read<T>(&mut self) -> <Self::Mode as Mode>::Output<T>
    where
        T: ArrayStreamDeserialize<Self::Mode> {
        todo!()
    }
    
    fn next_is_null(&mut self) -> <Self::Mode as Mode>::Output<bool> {
        self.cursor.next_is_null()
    }
    
    fn read_null(&mut self) -> <Self::Mode as Mode>::Output<()> {
        self.cursor.read_null()
    }

}