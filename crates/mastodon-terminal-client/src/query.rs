//! Query component decoding shared by pagination and OAuth callbacks.

/// Decode form query bytes: `+` becomes space, malformed escapes stay literal,
/// and invalid UTF-8 becomes the replacement character.
pub(crate) fn decode_query_component(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && let (Some(h), Some(l)) = (
                b.get(i + 1).copied().and_then(hex),
                b.get(i + 2).copied().and_then(hex),
            )
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::decode_query_component;

    #[test]
    fn query_component_boundaries() {
        for (encoded, decoded) in [
            ("", ""),
            ("a+b%2Bc", "a b+c"),
            ("%", "%"),
            ("%2", "%2"),
            ("%zz%2g%g2", "%zz%2g%g2"),
            ("%%41", "%A"),
            ("%FF%FE", "��"),
            ("%E7%8C", "�"),
            ("%E7%8C%AB+猫", "猫 猫"),
            ("%00", "\0"),
        ] {
            assert_eq!(decode_query_component(encoded), decoded, "{encoded:?}");
        }
    }
}
