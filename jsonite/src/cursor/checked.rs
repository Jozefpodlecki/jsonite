use crate::cursor::core::{Core};
use crate::scan;
use crate::error::{Error, Result};
use std::io::BufRead;

pub enum Frame {
    Object(bool),
    Array(bool)
}

pub struct CheckedCursor<R: BufRead> {
    core: Core<R>,
    stack: Vec<Frame>
}

impl<R: BufRead> CheckedCursor<R> {
    pub fn new(reader: R) -> Self {
        Self { core: Core::new(reader), stack: vec![] }
    }

    fn skip_whitespace(&mut self) -> Result<()> {
        self.core.fill_buf()?;
        let n = scan::skip_whitespace(self.core.slice());
        self.core.pos += n;

        Ok(())
    }

    fn bump(&mut self) -> Result<u8> {
        self.core.fill_buf()?;
        if self.core.pos >= self.core.cap {
            return Err(Error::eof());
        }
        let b = self.core.buf[self.core.pos];
        self.core.pos += 1;

        Ok(b)
    }

    pub fn begin_array(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'[' { return Err(Error::unexpected("[", b as char)); }
        self.stack.push(Frame::Array(true));

        Ok(())
    }

    pub fn end_array(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b']' { return Err(Error::unexpected("]", b as char)); }
        match self.stack.pop() {
            Some(Frame::Array { .. }) => Ok(()),
            _ => Err(Error::syntax("unexpected ']'")),
        }
    }

     pub fn array_finished(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        Ok(self.core.slice().first().copied() == Some(b']'))
    }

    pub fn consume_comma(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        if self.core.slice().first().copied() == Some(b',') {
            self.bump()?;
        }
        Ok(())
    }

    pub fn begin_object(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'{' { return Err(Error::unexpected("{", b as char)); }

        Ok(())
    }

    pub fn end_object(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'}' { return Err(Error::unexpected("}", b as char)); }
        match self.stack.pop() {
            Some(Frame::Object { .. }) => Ok(()),
            _ => Err(Error::syntax("unexpected '}'")),
        }
    }

    pub fn object_finished(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        Ok(self.core.slice().first().copied() == Some(b'}'))
    }

    pub fn read_field_name(&mut self) -> Result<String> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'"' {
            return Err(Error::unexpected("\"", b as char));
        }

        let mut result = String::new();

        loop {
            let c = self.bump()?;
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump()?;
                    let decoded = match esc {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\x08',
                        b'f' => '\x0C',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let mut codepoint = 0u16;
                            for _ in 0..4 {
                                let hex = self.bump()?;
                                codepoint = codepoint * 16 + match hex {
                                    b'0'..=b'9' => (hex - b'0') as u16,
                                    b'a'..=b'f' => (hex - b'a' + 10) as u16,
                                    b'A'..=b'F' => (hex - b'A' + 10) as u16,
                                    _ => return Err(Error::syntax("invalid \\u escape")),
                                };
                            }
                            std::char::from_u32(codepoint as u32)
                                .ok_or_else(|| Error::syntax("invalid unicode escape"))?
                        }
                        _ => return Err(Error::syntax("invalid escape character")),
                    };
                    result.push(decoded);
                }
                _ => result.push(c as char),
            }
        }

        self.skip_whitespace()?;
        let colon = self.bump()?;
        if colon != b':' {
            return Err(Error::unexpected(":", colon as char));
        }

        Ok(result)
    }

    pub fn skip_field_name(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'"' {
            return Err(Error::unexpected("\"", b as char));
        }

        loop {
            let c = self.bump()?;
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump()?;
                    if esc == b'u' {
                        for _ in 0..4 {
                            let _ = self.bump()?;
                        }
                    }
                }
                _ => {}
            }
        }

        self.skip_whitespace()?;
        let colon = self.bump()?;
        if colon != b':' {
            return Err(Error::unexpected(":", colon as char));
        }

        Ok(())
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        self.parse_unsigned()
    }

    pub fn read_u16(&mut self) -> Result<u16> {
        self.parse_unsigned()
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        self.parse_unsigned()
    }

    pub fn read_u64(&mut self) -> Result<u64> {
        self.parse_unsigned()
    }

    pub fn read_i8(&mut self) -> Result<i8> {
        self.parse_signed()
    }

    pub fn read_i16(&mut self) -> Result<i16> {
        self.parse_signed()
    }

    pub fn read_i32(&mut self) -> Result<i32> {
        self.parse_signed()
    }

    pub fn read_i64(&mut self) -> Result<i64> {
        self.parse_signed()
    }

    pub fn read_f32(&mut self) -> Result<f32> {
        self.skip_whitespace()?;
        let mut s = String::new();

        loop {
            let b = self.core.slice().first().copied().unwrap_or(0);
            match b {
                b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E' => {
                    s.push(b as char);
                    self.core.pos += 1;
                }
                _ => break,
            }
        }
        
        s.parse::<f32>().map_err(|_| Error::invalid_number("failed to parse f64"))
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        self.skip_whitespace()?;
        let mut s = String::new();
        loop {
            let b = self.core.slice().first().copied().unwrap_or(0);
            match b {
                b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E' => {
                    s.push(b as char);
                    self.core.pos += 1;
                }
                _ => break,
            }
        }
        s.parse::<f64>().map_err(|_| Error::invalid_number("failed to parse f64"))
    }

    pub fn read_string(&mut self) -> Result<String> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'"' { return Err(Error::unexpected("\"", b as char)); }

        let mut result = String::new();
        loop {
            let c = self.bump()?;
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump()?;
                    let escaped_char = match esc {
                        b'"' => '"', b'\\' => '\\', b'/' => '/',
                        b'b' => '\x08', b'f' => '\x0c', b'n' => '\n',
                        b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let mut codepoint = 0u16;
                            for _ in 0..4 {
                                let hex = self.bump()?;
                                codepoint = codepoint * 16 + match hex {
                                    b'0'..=b'9' => (hex - b'0') as u16,
                                    b'a'..=b'f' => (hex - b'a' + 10) as u16,
                                    b'A'..=b'F' => (hex - b'A' + 10) as u16,
                                    _ => return Err(Error::syntax("invalid \\u escape")),
                                };
                            }
                            std::char::from_u32(codepoint as u32)
                                .ok_or_else(|| Error::syntax("invalid unicode escape"))?
                        }
                        _ => return Err(Error::syntax("invalid escape character")),
                    };
                    result.push(escaped_char);
                }
                _ => result.push(c as char),
            }
        }
        Ok(result)
    }

    pub fn read_bool(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        let b = self.core.slice().first().copied().unwrap_or(0);

        match b {
            b't' => {
                let expected = b"true";
                if self.core.slice().starts_with(expected) {
                    self.core.pos += expected.len();
                    Ok(true)
                } else {
                    Err(crate::error::Error::invalid_literal("true"))
                }
            }
            b'f' => {
                let expected = b"false";
                if self.core.slice().starts_with(expected) {
                    self.core.pos += expected.len();
                    Ok(false)
                } else {
                    Err(crate::error::Error::invalid_literal("false"))
                }
            }
            _ => Err(crate::error::Error::syntax("expected boolean")),
        }
    }

    pub fn next_is_null(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        Ok(self.core.slice().first().copied() == Some(b'n'))
    }

    pub fn read_null(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let mut buf = [0u8; 4];
        self.core.reader.read_exact(&mut buf)?;
        if &buf == b"null" { Ok(()) } else { Err(Error::invalid_literal("null")) }
    }

    fn parse_signed<T>(&mut self) -> Result<T>
    where
        T: TryFrom<i64>,
    {
        self.skip_whitespace()?;

        let mut negative = false;
        if let Some(&b'-') = self.core.slice().first() {
            negative = true;
            self.core.pos += 1;
        }

        let mut val: i64 = 0;
        let mut seen = false;

        loop {
            let b = self.core.slice().first().copied().unwrap_or(0);
            if b >= b'0' && b <= b'9' {
                val = val
                    .checked_mul(10)
                    .and_then(|v| v.checked_add((b - b'0') as i64))
                    .ok_or_else(|| {
                        Error::number_overflow(val.to_string(), std::any::type_name::<T>())
                    })?;
                self.core.pos += 1;
                seen = true;
            } else {
                break;
            }
        }

        if !seen {
            return Err(Error::syntax("expected integer"));
        }

        if negative {
            val = val
                .checked_neg()
                .ok_or_else(|| {
                    Error::number_underflow(val.to_string(), std::any::type_name::<T>())
                })?;
        }

        T::try_from(val)
            .map_err(|_| Error::number_overflow(val.to_string(), std::any::type_name::<T>()))
    }

    fn parse_unsigned<T>(&mut self) -> Result<T>
    where
        T: TryFrom<u64>,
    {
        self.skip_whitespace()?;

        let mut val: u64 = 0;
        let mut seen = false;

        loop {
            let b = self.core.slice().first().copied().unwrap_or(0);
            if b >= b'0' && b <= b'9' {
                val = val
                    .checked_mul(10)
                    .and_then(|v| v.checked_add((b - b'0') as u64))
                    .ok_or_else(|| Error::syntax("integer overflow"))?;
                self.core.pos += 1;
                seen = true;
            } else {
                break;
            }
        }

        if !seen {
            return Err(Error::syntax("expected integer"));
        }

        T::try_from(val)
            .map_err(|_| Error::number_overflow(val.to_string(), std::any::type_name::<T>()))
    }
}