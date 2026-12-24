#![no_main]

include!("common.rs");
mod fixture;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let conversation = fixture::bytes(b"conversation", text);
    let nonce = fixture::bytes(b"nonce", text);
    let _ = nip44::decrypt(&conversation, text);
    if let Ok(payload) = nip44::encrypt(&conversation, &nonce, text) {
        assert_eq!(
            nip44::decrypt(&conversation, &payload).unwrap().as_str(),
            text
        );
        use base64::Engine;
        let mut bytes = base64::engine::general_purpose::STANDARD
            .decode(payload)
            .unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        assert!(
            nip44::decrypt(
                &conversation,
                &base64::engine::general_purpose::STANDARD.encode(bytes)
            )
            .is_err()
        );
    }
});
