use std::{hint::unreachable_unchecked, io::{BufRead, Read}};
use crate::error::{Error, Result};

/// Represents the type of frame we are currently parsing
#[derive(Debug, Clone, Copy)]
enum Frame {
    Array { first: bool },
    Object { first: bool },
}

/// The main JSON streaming cursor.
pub struct JsonCursor<R: BufRead> {
    reader: R,
    buf: Vec<u8>,
    pos: usize,
    cap: usize,
    stack: Vec<Frame>,
}

impl<R: BufRead> JsonCursor<R> {
    /// Create a new cursor from a reader
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buf: vec![0; 8192],
            pos: 0,
            cap: 0,
            stack: Vec::new(),
        }
    }

    /// Refill the internal buffer if needed
    fn fill_buf(&mut self) -> Result<()> {
        if self.pos >= self.cap {
            self.cap = self.reader.read(&mut self.buf)?;
            self.pos = 0;
            if self.cap == 0 {
                return Err(Error::eof());
            }
        }
        Ok(())
    }

    /// Peek next byte without advancing
    fn peek(&mut self) -> Result<u8> {
        self.fill_buf()?;
        Ok(self.buf[self.pos])
    }

    /// Consume next byte
    fn bump(&mut self) -> Result<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Ok(b)
    }

    /// Consume whitespace until next token
    fn skip_whitespace(&mut self) -> Result<()> {
        loop {
            let b = self.peek()?;
            match b {
                b' ' | b'\n' | b'\r' | b'\t' => {
                    self.pos += 1;
                }
                _ => return Ok(()),
            }
        }
    }

    // -------------------------
    // Array handling
    // -------------------------

    pub fn begin_array(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'[' {
            return Err(Error::unexpected("[", b as char));
        }
        self.stack.push(Frame::Array { first: true });
        Ok(())
    }

    pub fn end_array(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b']' {
            return Err(Error::unexpected("]", b as char));
        }
        match self.stack.pop() {
            Some(Frame::Array { .. }) => Ok(()),
            _ => Err(Error::syntax("unexpected ']'")),
        }
    }

    pub fn array_finished(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        match self.peek()? {
            b']' => Ok(true),
            _ => Ok(false),
        }
    }

    pub fn consume_comma(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.peek()?;
        if b == b',' {
            self.bump()?;
        }
        Ok(())
    }

    pub fn begin_object_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b'{' {
            unsafe { unreachable_unchecked() };
        }
        self.stack.push(Frame::Object { first: true });
    }

    pub fn end_object_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b'}' {
            unsafe { unreachable_unchecked() };
        }
        match self.stack.pop() {
            Some(Frame::Object { .. }) => {}
            _ => unsafe { unreachable_unchecked() },
        }
    }

    pub fn begin_object(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'{' {
            return Err(Error::unexpected("{", b as char));
        }
        self.stack.push(Frame::Object { first: true });
        Ok(())
    }

    pub fn end_object(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'}' {
            return Err(Error::unexpected("}", b as char));
        }
        match self.stack.pop() {
            Some(Frame::Object { .. }) => Ok(()),
            _ => Err(Error::syntax("unexpected '}'")),
        }
    }

    pub fn object_finished(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        match self.peek()? {
            b'}' => Ok(true),
            _ => Ok(false),
        }
    }

    pub fn read_field_name(&mut self) -> Result<String> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'"' {
            return Err(Error::unexpected("\"", b as char));
        }
        // Scan until closing quote
        let start = self.pos;
        loop {
            let c = self.bump()?;
            if c == b'"' {
                let s = String::from_utf8(self.buf[start..self.pos - 1].to_vec())
                    .map_err(|_| Error::invalid_string("invalid UTF-8 in field name"))?;

                self.skip_whitespace()?;
                let colon = self.bump()?;
                if colon != b':' {
                    return Err(Error::unexpected(":", colon as char));
                }
                
                return Ok(s);
            }
        }
    }

    // -------------------------
    // Value primitives
    // -------------------------

    pub fn read_u64(&mut self) -> Result<u64> {
        self.skip_whitespace()?;
        // naive parsing for example
        let mut val: u64 = 0;
        let mut seen = false;
        loop {
            let b = self.peek()?;
            if b >= b'0' && b <= b'9' {
                val = val * 10 + (b - b'0') as u64;
                self.pos += 1;
                seen = true;
            } else {
                break;
            }
        }
        if seen {
            Ok(val)
        } else {
            Err(Error::syntax("expected u64 number"))
        }
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        self.skip_whitespace()?;
        let mut s = String::new();
        loop {
            let b = self.peek()?;
            match b {
                b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E' => {
                    s.push(b as char);
                    self.pos += 1;
                }
                _ => break,
            }
        }
        s.parse::<f64>()
            .map_err(|_| Error::invalid_number("failed to parse f64"))
    }

    // pub fn read_string(&mut self) -> Result<String> {
    //     self.skip_whitespace()?;
    //     let b = self.bump()?;
    //     if b != b'"' {
    //         return Err(Error::unexpected("\"", b as char));
    //     }
    //     let start = self.pos;
    //     loop {
    //         let c = self.bump()?;
    //         if c == b'"' {
    //             return std::str::from_utf8(&self.buf[start..self.pos - 1])
    //                 .map(|s| s.to_string())
    //                 .map_err(|_| Error::invalid_string("invalid UTF-8 in string"));
    //         }
    //     }
    // }

    pub fn read_string(&mut self) -> Result<String> {
        self.skip_whitespace()?;
        let b = self.bump()?;
        if b != b'"' {
            return Err(Error::unexpected("\"", b as char));
        }

        let mut result = String::new();
            loop {
                let c = self.bump()?;
                match c {
                    b'"' => break, // end of string
                    b'\\' => {
                        // escaped character
                        let esc = self.bump()?;
                        let escaped_char = match esc {
                            b'"' => '"',
                            b'\\' => '\\',
                            b'/' => '/',
                            b'b' => '\x08',
                            b'f' => '\x0c',
                            b'n' => '\n',
                            b'r' => '\r',
                            b't' => '\t',
                            b'u' => {
                                // Unicode escape, e.g. \u1234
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
                    _ => {
                        result.push(c as char);
                    }
                }
            }

            Ok(result)
    }

    pub fn next_is_null(&mut self) -> Result<bool> {
        self.skip_whitespace()?;
        let b = self.peek()?;
        Ok(b == b'n')
    }

    pub fn read_null(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let mut buf = [0u8; 4];
        self.reader.read_exact(&mut buf)?;
        if &buf == b"null" {
            Ok(())
        } else {
            Err(Error::invalid_literal("null"))
        }
    }

    pub fn skip_value(&mut self) -> Result<()> {
        self.skip_whitespace()?;
        let b = self.peek()?;
        match b {
            b'{' => {
                self.begin_object()?;
                while !self.object_finished()? {
                    self.read_field_name()?;
                    self.skip_value()?;
                    self.consume_comma()?;
                }
                self.end_object()?;
            }
            b'[' => {
                self.begin_array()?;
                while !self.array_finished()? {
                    self.skip_value()?;
                    self.consume_comma()?;
                }
                self.end_array()?;
            }
            b'"' => {
                self.read_string()?;
            }
            b'-' | b'0'..=b'9' => {
                self.read_f64()?; // consume number
            }
            b'n' => {
                self.read_null()?;
            }
            b't' | b'f' => {
                // true / false
                let mut buf = [0u8; 5];
                self.reader.read_exact(&mut buf)?;
            }
            _ => return Err(Error::syntax("unexpected token")),
        }
        Ok(())
    }

    /// Track whether the current element is first (for comma handling)
    pub fn is_first_array_element(&self) -> bool {
        match self.stack.last() {
            Some(Frame::Array { first }) => *first,
            _ => false,
        }
    }

    /// Mark that we have just read an array element
    pub fn mark_array_element_read(&mut self) {
        if let Some(Frame::Array { first }) = self.stack.last_mut() {
            *first = false;
        }
    }

    // Unchecked variants for speed
    pub fn array_finished_unchecked(&mut self) -> bool {
        self.skip_whitespace().unwrap();
        match self.peek().unwrap() {
            b']' => true,
            _ => false,
        }
    }

    pub fn is_first_array_element_unchecked(&self) -> bool {
        match self.stack.last() {
            Some(Frame::Array { first }) => *first,
            _ => false,
        }
    }

    pub fn mark_array_element_read_unchecked(&mut self) {
        if let Some(Frame::Array { first }) = self.stack.last_mut() {
            *first = false;
        }
    }

    pub fn read_field_name_unchecked(&mut self) -> String {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b'"' {
            unsafe { unreachable_unchecked() };
        }

        let start = self.pos;
        loop {
            let c = self.bump_unchecked();
            if c == b'"' {
                let s = String::from_utf8(self.buf[start..self.pos - 1].to_vec())
                    .expect("invalid UTF-8 in field name");

                self.skip_whitespace_unchecked();
                let colon = self.bump_unchecked();
                if colon != b':' {
                    panic!("expected ':' after field name");
                }
                return s;
            }
        }
    }

    pub fn read_u64_unchecked(&mut self) -> u64 {
        self.skip_whitespace_unchecked();
        let mut val: u64 = 0;
        let mut seen = false;
        loop {
            let b = self.peek_unchecked();
            if b >= b'0' && b <= b'9' {
                val = val * 10 + (b - b'0') as u64;
                self.pos += 1;
                seen = true;
            } else {
                break;
            }
        }
        if seen {
            val
        } else {
            panic!("expected u64 number");
        }
    }

    pub fn read_f64_unchecked(&mut self) -> f64 {
        self.skip_whitespace_unchecked();
        let mut s = String::new();
        loop {
            let b = self.peek_unchecked();
            match b {
                b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E' => {
                    s.push(b as char);
                    self.pos += 1;
                }
                _ => break,
            }
        }
        s.parse::<f64>().expect("failed to parse f64")
    }

    pub fn read_string_unchecked(&mut self) -> String {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b'"' {
            panic!("expected '\"' at start of string");
        }

        let start = self.pos;
        loop {
            let c = self.bump_unchecked();
            if c == b'"' {
                return std::str::from_utf8(&self.buf[start..self.pos - 1])
                    .expect("invalid UTF-8 in string")
                    .to_string();
            }
        }
    }

    pub fn consume_comma_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        if self.peek_unchecked() == b',' {
            self.pos += 1;
        }
    }

    // ------------------------
    // Low-level unchecked helpers
    // ------------------------
    fn peek_unchecked(&mut self) -> u8 {
        self.fill_buf().unwrap();
        self.buf[self.pos]
    }

    fn bump_unchecked(&mut self) -> u8 {
        let b = self.peek_unchecked();
        self.pos += 1;
        b
    }

    fn skip_whitespace_unchecked(&mut self) {
        loop {
            let b = self.peek_unchecked();
            match b {
                b' ' | b'\n' | b'\r' | b'\t' => self.pos += 1,
                _ => break,
            }
        }
    }

    pub fn object_finished_unchecked(&mut self) -> bool {
        self.skip_whitespace_unchecked();
        match self.peek_unchecked() {
            b'}' => true,
            _ => false,
        }
    }

    pub fn next_is_null_unchecked(&mut self) -> bool {
        self.skip_whitespace_unchecked();
        self.peek_unchecked() == b'n'
    }

    pub fn read_null_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let mut buf = [0u8; 4];
        self.reader.read_exact(&mut buf).unwrap();
        if &buf != b"null" {
            panic!("expected null literal");
        }
    }

    pub fn begin_array_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b'[' {
            panic!("expected '[' to begin array");
        }
        self.stack.push(Frame::Array { first: true });
    }

    pub fn end_array_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let b = self.bump_unchecked();
        if b != b']' {
            panic!("expected ']' to end array");
        }
        match self.stack.pop() {
            Some(Frame::Array { .. }) => {}
            _ => panic!("mismatched array end"),
        }
    }

    pub fn skip_value_unchecked(&mut self) {
        self.skip_whitespace_unchecked();
        let b = self.peek_unchecked();
        match b {
            b'{' => {
                self.begin_object_unchecked();
                while !self.object_finished_unchecked() {
                    // skip key
                    self.read_field_name_unchecked();
                    // skip value
                    self.skip_value_unchecked();
                    if !self.object_finished_unchecked() {
                        self.consume_comma_unchecked();
                    }
                }
                self.end_object_unchecked();
            }
            b'[' => {
                self.begin_array_unchecked();
                while !self.array_finished_unchecked() {
                    self.skip_value_unchecked();
                    if !self.array_finished_unchecked() {
                        self.consume_comma_unchecked();
                    }
                    self.mark_array_element_read_unchecked();
                }
                self.end_array_unchecked();
            }
            b'"' => {
                self.read_string_unchecked();
            }
            b'-' | b'0'..=b'9' => {
                self.read_f64_unchecked();
            }
            b'n' => {
                self.read_null_unchecked();
            }
            b't' | b'f' => {
                // consume true/false
                let mut buf = [0u8; 5]; // enough for "true" or "false"
                self.reader.read_exact(&mut buf).unwrap();
            }
            _ => unsafe { unreachable_unchecked() },
        }
    }
}