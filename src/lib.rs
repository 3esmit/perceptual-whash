#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// Hash the 1024-pixel-wide JPEG collage used by VideoHash.
pub fn hash_collage(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    if image.width != 1024
        || !(1024..=2048).contains(&image.height)
        || image.pixels.len() != image.width * image.height * 3
    {
        return Err("invalid video collage");
    }
    Ok(algorithm::hash(image))
}

/// Fingerprint a packed RGB8 image with 1 to 1024 pixels on each axis.
pub fn hash(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    image.validate()?;
    Ok(algorithm::hash(image))
}

#[test]
fn rejects_incomplete_rgb_data() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0, 1],
    };
    assert!(hash(&frame).is_err());
}
