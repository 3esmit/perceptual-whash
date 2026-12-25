//! ImageHash's default 64-bit Haar wavelet hash.

use perceptual_core::math::median;
use perceptual_core::pixels::{gray_lanczos, pack_hex};
use std::f64::consts::FRAC_1_SQRT_2;

const HASH_SIDE: usize = 8;

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let shorter = image.width.min(image.height).max(HASH_SIDE);
    let side = 1usize << shorter.ilog2();
    let mut pixels: Vec<f64> = gray_lanczos(image, side, side)
        .into_iter()
        .map(|p| f64::from(p) / 255.0)
        .collect();

    // Remove the coarsest LL coefficient. Subtracting the mean directly
    // changes rounding at the median for images with repeated intensities.
    let mut stride = 1;
    while stride < side {
        transform(&mut pixels, side, stride, false);
        stride *= 2;
    }
    pixels[0] = 0.0;
    while stride > 1 {
        stride /= 2;
        transform(&mut pixels, side, stride, true);
    }

    // The second decomposition only needs LL. Compact it into the start of
    // the buffer after each level until it contains one value per hash bit.
    let mut width = side;
    while width > HASH_SIDE {
        let half = width / 2;
        for row in 0..half {
            for col in 0..half {
                let i = 2 * (row * width + col);
                let left = haar(pixels[i], pixels[i + width]).0;
                let right = haar(pixels[i + 1], pixels[i + width + 1]).0;
                pixels[row * half + col] = haar(left, right).0;
            }
        }
        width = half;
    }
    let low = &pixels[..HASH_SIDE * HASH_SIDE];
    let threshold = median(low);
    vec![pack_hex(low.iter().map(|&value| value > threshold))]
}

fn haar(a: f64, b: f64) -> (f64, f64) {
    let a = a * FRAC_1_SQRT_2;
    let b = b * FRAC_1_SQRT_2;
    (a + b, a - b)
}

// Interleave the four subbands in place, leaving LL at each block's origin.
// PyWavelets filters columns first and reverses the order for reconstruction.
fn transform(p: &mut [f64], side: usize, stride: usize, inverse: bool) {
    let down = stride * side;
    let (first, second) = if inverse {
        (stride, down)
    } else {
        (down, stride)
    };
    for row in (0..side).step_by(2 * stride) {
        for col in (0..side).step_by(2 * stride) {
            let i = row * side + col;
            let (a, c) = haar(p[i], p[i + first]);
            let (b, d) = haar(p[i + second], p[i + second + first]);
            (p[i], p[i + second]) = haar(a, b);
            (p[i + first], p[i + first + second]) = haar(c, d);
        }
    }
}

#[test]
fn matches_imagehash_with_median_ties_after_ll_removal() {
    let mut pixels = [0; 32 * 32 * 3];
    for (i, rgb) in pixels.chunks_exact_mut(3).enumerate() {
        let (y, x) = (i / 32, i % 32);
        rgb.fill(((17 * y + 13 * x + 5 * y * x) % 256) as u8);
    }
    let image = crate::Rgb {
        width: 32,
        height: 32,
        pixels: &pixels,
    };
    assert_eq!(hash(&image), ["5aa6d9e46182f9b2"]);
}
