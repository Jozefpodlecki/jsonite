use crate::cursor::core::{Core, Frame};
use crate::scan;
use std::io::BufRead;
use std::hint::unreachable_unchecked;

pub struct UncheckedCursor<R: BufRead> {
    core: Core<R>,
}

impl<R: BufRead> UncheckedCursor<R> {
    pub fn new(reader: R) -> Self {
        Self { core: Core::new(reader) }
    }

    fn skip_whitespace(&mut self) {
        self.core.fill_buf().unwrap();
        let n = scan::skip_whitespace(self.core.slice());
        self.core.pos += n;
    }

    
    fn bump(&mut self) -> u8 {
        self.core.fill_buf().unwrap();
        let b = self.core.buf[self.core.pos];
        self.core.pos += 1;
        b
    }

    pub fn begin_array(&mut self) {
        self.skip_whitespace();
        let b = self.bump();

        self.core.stack.push(Frame::Array { first: true });
    }

    pub fn end_array(&mut self) {
        self.skip_whitespace();
        let b = self.bump();
        if b != b']' { unsafe { unreachable_unchecked() }; }
        self.core.stack.pop();
    }

    pub fn array_finished(&mut self) -> bool {
        self.skip_whitespace();
        self.core.slice().first().copied() == Some(b']')
    }

    pub fn read_i8(&mut self) -> i8 {
        self.parse_signed() as i8
    }

    pub fn read_i16(&mut self) -> i16 {
        self.parse_signed() as i16
    }

    pub fn read_i32(&mut self) -> i32 {
        self.parse_signed() as i32
    }

    pub fn read_i64(&mut self) -> i64 {
        self.parse_signed()
    }

    pub fn read_u64(&mut self) -> u64 {
        self.parse_unsigned()
    }

    pub fn read_u32(&mut self) -> u32 {
        self.parse_unsigned() as u32
    }

    pub fn read_u16(&mut self) -> u16 {
        self.parse_unsigned() as u16
    }

    pub fn read_u8(&mut self) -> u8 {
        self.parse_unsigned() as u8
    }

    pub fn read_f32(&mut self) -> f32 {
        self.skip_whitespace();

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

        unsafe { s.parse::<f32>().unwrap_unchecked() }
    }

    pub fn read_f64(&mut self) -> f64 {
        self.skip_whitespace();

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

        unsafe { s.parse::<f64>().unwrap_unchecked() }
    }

    pub fn read_string(&mut self) -> String {
        unsafe {
            self.skip_whitespace();
            let b = self.bump();
            if b != b'"' { unreachable_unchecked() }

            let start = self.core.pos;
            loop {
                let c = self.bump();
                if c == b'"' {
                    return String::from_utf8(self.core.buf[start..self.core.pos - 1].to_vec()).unwrap_unchecked()
                }
            }
        }
    }

    pub fn read_bool(&mut self) -> bool {
        self.skip_whitespace();
        let b = self.core.slice().first().copied().unwrap_or(0);

        match b {
            b't' => {
                self.core.pos += 4; // "true"
                true
            }
            b'f' => {
                self.core.pos += 5; // "false"
                false
            }
            _ => unsafe { std::hint::unreachable_unchecked() },
        }
    }

    pub fn consume_comma(&mut self) {
        self.skip_whitespace();

        if self.core.slice().first().copied() == Some(b',') {
            self.bump();
        }
    }

    pub fn next_is_null(&mut self) -> bool {
        self.skip_whitespace();

        self.core.slice().first().copied() == Some(b'n')
    }

    pub fn read_null(&mut self) {
        self.skip_whitespace();

        let mut buf = [0u8; 4];
        unsafe { self.core.reader.read_exact(&mut buf).unwrap_unchecked() };
    }

    pub fn begin_object(&mut self) {
        self.skip_whitespace();
        self.bump();
    }

    pub fn end_object(&mut self) {
        self.skip_whitespace();
        self.bump();
    }

    pub fn read_field_name(&mut self) -> String {
        self.skip_whitespace();
        self.bump();
        let mut result = String::new();

        loop {
            let c = self.bump();
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump();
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
                                let hex = self.bump();
                                codepoint = codepoint * 16 + match hex {
                                    b'0'..=b'9' => (hex - b'0') as u16,
                                    b'a'..=b'f' => (hex - b'a' + 10) as u16,
                                    b'A'..=b'F' => (hex - b'A' + 10) as u16,
                                    _ => unsafe { unreachable_unchecked() },
                                };
                            }

                            unsafe { std::char::from_u32(codepoint as u32).unwrap_unchecked() }
                        }
                        _ => unsafe { unreachable_unchecked() },
                    };
                    result.push(decoded);
                }
                _ => result.push(c as char),
            }
        }

        self.skip_whitespace();
        self.bump();

        result
    }

    pub fn skip_field_name(&mut self) {
        self.skip_whitespace();
        self.bump();

        loop {
            let c = self.bump();
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump();
                    if esc == b'u' {
                        for _ in 0..4 {
                            let _ = self.bump();
                        }
                    }
                }
                _ => {}
            }
        }

        self.skip_whitespace();
        self.bump();
    }

    fn parse_unsigned(&mut self) -> u64 {
        self.skip_whitespace();
        let mut val = 0u64;

        loop {
            let b = self.core.slice().first().copied().unwrap_or(0);
            if b >= b'0' && b <= b'9' {
                unsafe { 
                    val = val.checked_mul(10)
                             .and_then(|v| v.checked_add((b - b'0') as u64))
                             .unwrap_unchecked();
                }
                self.core.pos += 1;
            } else {
                break;
            }
        }

        val
    }

    fn parse_signed(&mut self) -> i64 {
        self.skip_whitespace();
        let negative = self.core.slice().first().copied() == Some(b'-');
        if negative { self.core.pos += 1; }
        let val = self.parse_unsigned() as i64;
        if negative { -val } else { val }
    }
}