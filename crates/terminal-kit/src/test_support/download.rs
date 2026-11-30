//! The same byte-first naming contract exercised by every download adapter.
use std::path::{Path, PathBuf};

/// Serve WebP with a deliberately false JPEG header and verify name and bytes.
/// The adapter must also declare JPEG in its protocol metadata.
pub fn format_contract(save: impl FnOnce(&str, &Path) -> PathBuf) -> std::io::Result<()> {
    let mut encoded = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut encoded, image::ImageFormat::WebP)
        .map_err(std::io::Error::other)?;
    let bytes = encoded.into_inner();
    let served = bytes.clone();
    let server = super::http::serve_http(move |_, _| {
        Some(super::http::Response {
            status: 200,
            headers: vec![("Content-Type", "image/jpeg".into())],
            body: served.clone(),
        })
    })?;
    let dir = tempfile::tempdir()?;
    let path = save(&format!("{}/picture.jpg", server.url()), dir.path());
    assert_eq!(path.extension(), Some(std::ffi::OsStr::new("webp")));
    assert_eq!(std::fs::read(path)?, bytes);
    Ok(())
}
