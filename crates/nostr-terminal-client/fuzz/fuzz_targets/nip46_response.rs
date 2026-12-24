#![no_main]

include!("common.rs");
mod fixture;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let conversation = fixture::bytes(b"conversation", text);
    let nonce = fixture::bytes(b"nonce", text);
    let Ok(key) = k256::schnorr::SigningKey::from_slice(&fixture::bytes(b"signer", text)) else {
        return;
    };
    let public = hex::encode(key.verifying_key().to_bytes());
    let Ok(payload) = nip44::encrypt(&conversation, &nonce, text) else {
        return;
    };
    // Authenticate arbitrary plaintext so it reaches the actual response parser.
    let event = event::Event::sign(
        &key,
        1,
        24133,
        vec![vec!["p".into(), public.clone()]],
        payload,
    )
    .unwrap();
    let _ = api::nip46::response(&event, &public, &public, &conversation, "request");
    assert_eq!(
        api::nip46::response(&event, &public, "unrelated", &conversation, "request").unwrap(),
        None
    );
});
