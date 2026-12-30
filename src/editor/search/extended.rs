fn numeric(kind: char, tail: &str) -> Option<(u16, usize)> {
    let (digits, base) = match kind {
        'b' => (8, 2),
        'd' => (3, 10),
        'o' => (3, 8),
        'x' => (2, 16),
        'u' => (4, 16),
        _ => return None,
    };
    let field = tail.get(..digits)?;
    if !field.chars().all(|c| c.is_digit(base)) {
        return None;
    }
    Some((u16::from_str_radix(field, base).ok()?, digits))
}

pub(super) fn decode(value: &str) -> String {
    let mut chars = value.chars();
    let mut output = String::with_capacity(value.len());
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            output.push(ch);
            continue;
        }
        let Some(kind) = chars.next() else {
            output.push(ch);
            break;
        };
        match kind {
            'r' => output.push('\r'),
            'n' => output.push('\n'),
            't' => output.push('\t'),
            '0' => output.push('\0'),
            '\\' => output.push('\\'),
            _ => {
                if let Some((unit, len)) = numeric(kind, chars.as_str()) {
                    let tail = &chars.as_str()[len..];
                    if let Some(decoded) = char::from_u32(u32::from(unit)) {
                        chars = tail.chars();
                        output.push(decoded);
                        continue;
                    }
                    if let Some(pair) = tail.strip_prefix(r"\u")
                        && let Some((low, width)) = numeric('u', pair)
                        && let Some(Ok(decoded)) = char::decode_utf16([unit, low]).next()
                    {
                        chars = pair[width..].chars();
                        output.push(decoded);
                        continue;
                    }
                }
                output.push(ch);
                output.push(kind);
            }
        }
    }
    output.replace("\r\n", "\n").replace('\r', "\n")
}
