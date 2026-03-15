use std::io::{BufRead, Result as IoResult};

/// Represents the type of frame we are currently parsing
#[derive(Debug, Clone, Copy)]
pub enum Frame {
    Array { first: bool },
    Object { first: bool },
}

pub struct Core<R: BufRead> {
    pub reader: R,
    pub buf: Vec<u8>,
    pub pos: usize,
    pub cap: usize,
    pub stack: Vec<Frame>,
}

impl<R: BufRead> Core<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buf: vec![0; 8192],
            pos: 0,
            cap: 0,
            stack: Vec::new(),
        }
    }

    pub fn fill_buf(&mut self) -> IoResult<()> {
        if self.pos >= self.cap {
            self.cap = self.reader.read(&mut self.buf)?;
            self.pos = 0;
        }
        Ok(())
    }

    pub fn slice(&self) -> &[u8] {
        &self.buf[self.pos..self.cap]
    }
}