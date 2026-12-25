# perceptual-whash

Rust implementation of the 64-bit ImageHash Haar wavelet hash.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-whash.git perceptual-whash
```

```rust
use perceptual_whash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_whash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The shorter side determines the power-of-two thumbnail size, with a minimum of eight pixels. The algorithm removes the coarsest coefficient, reconstructs the image and thresholds the 8×8 low-frequency band at its median.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
