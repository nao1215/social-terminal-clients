//! Deterministic test material for the two authenticated payload harnesses.
use k256::sha2::{Digest, Sha256};

// Keep the existing text corpora replayable, including short and empty inputs.
pub fn bytes(label: &[u8], text: &str) -> [u8; 32] {
    Sha256::new_with_prefix(label)
        .chain_update(text)
        .finalize()
        .into()
}
