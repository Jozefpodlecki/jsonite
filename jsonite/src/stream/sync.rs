use std::io::BufRead;

use crate::deserialize::ArrayStreamDeserialize;
use crate::error::Result;
use crate::*;

/// Iterator over a JSON array in streaming fashion.
///
/// `T` is the item type implementing `ArrayStreamDeserialize<M>`
/// `M` is the parsing mode (`Checked` or `Unchecked`)
pub struct ArrayStream<'a, R, T, M>
where
    R: BufRead,
    M: Mode,
    T: ArrayStreamDeserialize<M>,
{
    cursor: M::Cursor<R>,
    finished: bool,
    _marker: std::marker::PhantomData<(&'a T, M)>,
}

impl<'a, R, T> ArrayStream<'a, R, T, Checked>
where
    R: BufRead,
    T: ArrayStreamDeserialize<Checked>,
{
    pub fn from_reader(reader: R) -> Result<Self> {
        let mut cursor = CheckedCursor::new(reader);
        cursor.begin_array()?;
        Ok(Self {
            cursor,
            finished: false,
            _marker: std::marker::PhantomData,
        })
    }
}

impl<'a, R, T> ArrayStream<'a, R, T, Unchecked>
where
    R: BufRead,
    T: ArrayStreamDeserialize<Unchecked>,
{
    pub fn from_reader(reader: R) -> Self {
        let mut cursor = UncheckedCursor::new(reader);
        cursor.begin_array();
        Self {
            cursor,
            finished: false,
            _marker: std::marker::PhantomData,
        }
    }
}

pub struct ArrayStreamDeserializeIteratorChecked<'a, R: BufRead> {
    pub cursor: &'a mut CheckedCursor<R>,
}

impl<'a, R: BufRead> ArrayStreamDeserializeIteratorChecked<'a, R> {
    pub fn new(cursor: &'a mut CheckedCursor<R>) -> Self {
        Self { cursor }
    }

    pub fn read_u64(&mut self) -> Result<u64> {
        self.cursor.read_u64()
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        self.cursor.read_f64()
    }

    pub fn read_string(&mut self) -> Result<String> {
        self.cursor.read_string()
    }

    pub fn read_object<T: ArrayStreamDeserialize<Checked>>(
        &mut self,
    ) -> Result<T> {
        T::deserialize(self)
    }

    pub fn read_array<T: ArrayStreamDeserialize<Checked>>(
        &mut self,
    ) -> Result<Vec<T>> {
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

    pub fn read_optional_object<T: ArrayStreamDeserialize<Checked>>(
        &mut self,
    ) -> Result<Option<T>> {
        if self.cursor.next_is_null()? {
            self.cursor.read_null()?;
            Ok(None)
        } else {
            Ok(Some(T::deserialize(self)?))
        }
    }
}

pub struct ArrayStreamDeserializeIteratorUnchecked<'a, R: BufRead> {
    pub cursor: &'a mut UncheckedCursor<R>,
}

impl<'a, R: BufRead> ArrayStreamDeserializeIteratorUnchecked<'a, R> {
    pub fn new(cursor: &'a mut UncheckedCursor<R>) -> Self {
        Self { cursor }
    }

    pub fn read_u64(&mut self) -> u64 {
        self.cursor.read_u64()
    }

    pub fn read_f64(&mut self) -> f64 {
        self.cursor.read_f64()
    }

    pub fn read_string(&mut self) -> String {
        self.cursor.read_string()
    }

    pub fn read_object<T: ArrayStreamDeserialize<Unchecked>>(&mut self) -> T {
        T::deserialize(self)
    }

    pub fn read_array<T: ArrayStreamDeserialize<Unchecked>>(&mut self) -> Vec<T> {
        let mut vec = Vec::new();
        self.cursor.begin_array();
        while !self.cursor.array_finished() {
            let item = T::deserialize(self);
            vec.push(item);
            self.cursor.consume_comma();
        }
        self.cursor.end_array();
        vec
    }

    pub fn read_optional_object<T: ArrayStreamDeserialize<Unchecked>>(
        &mut self,
    ) -> Option<T> {
        if self.cursor.next_is_null() {
            self.cursor.read_null();
            None
        } else {
            Some(T::deserialize(self))
        }
    }
}

impl<'a, R, T> Iterator for ArrayStream<'a, R, T, Checked>
where
    R: BufRead,
    T: ArrayStreamDeserialize<Checked>,
{
    type Item = Result<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        match self.cursor.array_finished() {
            Ok(true) => {
                self.finished = true;

                if let Err(e) = self.cursor.end_array() {
                    return Some(Err(e));
                }

                return None;
            }
            Ok(false) => {}
            Err(e) => return Some(Err(e)),
        }

        let mut it = ArrayStreamDeserializeIteratorChecked::new(&mut self.cursor);

        let item = T::deserialize(&mut it);

        if let Err(e) = self.cursor.consume_comma() {
            return Some(Err(e));
        }

        Some(item)
    }
}

impl<'a, R, T> Iterator for ArrayStream<'a, R, T, Unchecked>
where
    R: BufRead,
    T: ArrayStreamDeserialize<Unchecked>,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        match self.cursor.array_finished() {
            true => {
                self.finished = true;
                self.cursor.end_array();

                return None;
            },
            false => {}
        }

        let mut it = ArrayStreamDeserializeIteratorUnchecked::new(&mut self.cursor);

        let item = T::deserialize(&mut it);
        self.cursor.consume_comma();

        Some(item)
    }
}