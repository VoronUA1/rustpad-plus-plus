use sha2::Digest;
pub fn digest(id: &str, bytes: &[u8]) -> String {
    if id.contains("MD5") {
        hex(&md5::Md5::digest(bytes))
    } else if id.contains("SHA1") {
        hex(&sha1::Sha1::digest(bytes))
    } else if id.contains("SHA512") {
        hex(&sha2::Sha512::digest(bytes))
    } else {
        hex(&sha2::Sha256::digest(bytes))
    }
}

pub fn functions(text: &str) -> Vec<(usize, String)> {
    let Ok(pattern) = regex::Regex::new(
        r"^\s*(?:(?:pub|public|private|static|async|export|protected|virtual)\s+)*(?:fn|def|class|struct|enum|trait|interface|function|func|impl|mod|sub|type|(?:[\w:<>*&]+)\s+\w+\s*\()\b?",
    ) else {
        return vec![];
    };
    text.lines()
        .enumerate()
        .filter(|(_, s)| pattern.is_match(s))
        .map(|(i, s)| (i, s.trim().chars().take(120).collect()))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}
