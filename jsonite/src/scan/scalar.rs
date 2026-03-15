pub fn skip_whitespace(bytes: &[u8]) -> usize {
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\n' | b'\r' | b'\t' => i += 1,
            _ => break,
        }
    }

    i
}

pub fn find_quote(bytes: &[u8]) -> Option<usize> {
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'"' {
            return Some(i);
        }
    }

    None
}

pub fn find_colon(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|&b| b == b':')
}