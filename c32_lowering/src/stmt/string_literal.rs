//! string literal parsing

/// parse a C string literal (with surrounding quotes) into raw bytes including NUL terminator.
/// handles basic escape sequences: \n, \t, \0, \\, \", \'.
pub fn parse_string_literal_bytes(spelling: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    // strip surrounding quotes
    let inner = if spelling.starts_with('"') && spelling.ends_with('"') && spelling.len() >= 2 {
        &spelling[1..spelling.len() - 1]
    } else {
        spelling
    };
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => bytes.push(b'\n'),
                Some('t') => bytes.push(b'\t'),
                Some('r') => bytes.push(b'\r'),
                Some('a') => bytes.push(b'\x07'),
                Some('b') => bytes.push(b'\x08'),
                Some('f') => bytes.push(b'\x0C'),
                Some('v') => bytes.push(b'\x0B'),
                Some('\\') => bytes.push(b'\\'),
                Some('"') => bytes.push(b'"'),
                Some('\'') => bytes.push(b'\''),
                Some(d @ '0'..='7') => {
                    // octal escape: \0, \00, \000, \377, etc.
                    let mut val = (d as u8) - b'0';
                    for _ in 0..2 {
                        if let Some(&next) = chars.as_str().as_bytes().first() {
                            if next >= b'0' && next <= b'7' {
                                val = val * 8 + (next - b'0');
                                chars.next();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    bytes.push(val);
                }
                Some('x') => {
                    // hex escape: \xNN
                    let mut val = 0u8;
                    let mut count = 0;
                    for _ in 0..2 {
                        if let Some(&next) = chars.as_str().as_bytes().first() {
                            if let Some(digit) = (next as char).to_digit(16) {
                                val = val * 16 + digit as u8;
                                chars.next();
                                count += 1;
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    if count > 0 {
                        bytes.push(val);
                    } else {
                        bytes.push(b'\\');
                        bytes.push(b'x');
                    }
                }
                Some(other) => {
                    bytes.push(b'\\');
                    let mut buf = [0u8; 4];
                    bytes.extend_from_slice(other.encode_utf8(&mut buf).as_bytes());
                }
                None => bytes.push(b'\\'),
            }
        } else {
            let mut buf = [0u8; 4];
            bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    bytes.push(0); // NUL terminator
    bytes
}
