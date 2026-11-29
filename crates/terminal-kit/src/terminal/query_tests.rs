use super::*;

#[test]
fn query_replies_preserve_keys_on_both_sides_of_status() {
    let mut query = Replies::default();
    for byte in b"j\x1b_Gi=31;OK\x1b\\\x1b[?1;4;28c\x1b[6;20;10t\x1b[0nk" {
        query.push(*byte);
    }
    assert!(query.done);
    assert_eq!(query.input, b"jk");
    assert_eq!(query.protocol(), Some(ProtocolType::Kitty));
    assert_eq!(query.font, Some((10, 20)));
}

#[test]
fn query_keeps_unicode_arrows_paste_and_unknown_sequences() {
    let input = "猫\x1b[A\x1b[200~paste\x1b[201~\x1b[99z";
    let mut query = Replies::default();
    for byte in input
        .bytes()
        .chain(b"\x1b[?4c\x1b[6;16;8t\x1b[0n".iter().copied())
    {
        query.push(byte);
    }
    assert_eq!(query.input, input.as_bytes());
    assert_eq!(query.protocol(), Some(ProtocolType::Sixel));
    assert_eq!(query.font, Some((8, 16)));
}

#[test]
fn incomplete_and_negative_replies_do_not_invent_graphics() {
    let mut query = Replies::default();
    for byte in b"\x1b_Gi=31;ENOENT\x1b\\\x1b[?1c\x1b[6;0;0t\x1b[0n" {
        query.push(*byte);
    }
    assert!(query.done);
    assert_eq!(query.protocol(), None);
    assert_eq!(query.font, None);
    assert!(query.input.is_empty());
    let mut query = Replies::default();
    for byte in b"x\x1b[" {
        query.push(*byte);
    }
    query.finish();
    assert_eq!(query.input, b"x\x1b[");
}

#[test]
fn escape_key_and_reply_shaped_paste_are_input() {
    let mut query = Replies::default();
    let keys = b"\x1b\x1b[200~literal \x1b[0n\x1b[201~";
    for byte in keys {
        query.push(*byte);
    }
    assert!(!query.done);
    for byte in b"\x1b[6;20;10t\x1b[0n" {
        query.push(*byte);
    }
    assert!(query.done);
    assert_eq!(query.input, keys);
    assert_eq!(query.font, Some((10, 20)));
}
