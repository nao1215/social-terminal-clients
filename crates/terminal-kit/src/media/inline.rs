//! Inline playback preference shared by all clients.
/// A valid environment override; unknown values leave the saved setting alone.
pub fn override_value(value: Option<&str>) -> Option<bool> {
    match value.map(str::trim) {
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => None,
    }
}
/// Preference before the renderer's kitty and image-capability checks.
pub fn preference(value: Option<&str>, saved: Option<bool>, kitty: bool) -> bool {
    override_value(value).or(saved).unwrap_or(kitty)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_settings_and_environment() {
        for kitty in [true, false] {
            assert_eq!(preference(None, None, kitty), kitty);
            for saved in [true, false] {
                assert_eq!(preference(Some("invalid"), Some(saved), kitty), saved);
                assert!(preference(Some(" 1 "), Some(saved), kitty));
                assert!(!preference(Some("0"), Some(saved), kitty));
            }
        }
    }
}
