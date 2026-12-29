# whash

Version 0.1.0

Rust implementation of the 64-bit ImageHash Haar wavelet hash.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ImageHash 4.3.2 | **98.08%** | 7.76×–120.34× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-whash.git --branch release/0.1 whash
```

```rust
use whash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = whash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The shorter side determines the power-of-two thumbnail size, with a minimum of eight pixels. The algorithm removes the coarsest coefficient, reconstructs the image and thresholds the 8×8 low-frequency band at its median.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **99.17% less** | 120.34× | 28.915 | 3,479.66 |
| 512×512 noise | **96.37% less** | 27.58× | 1,837.125 | 50,660.241 |
| 512×512 pattern | **98.73% less** | 79.02× | 1,214.961 | 96,003.99 |
| 640×480 noise | **87.12% less** | 7.76× | 2,235.478 | 17,356.115 |
| 1024×1024 noise | **98.08% less** | 52.15× | 5,478.499 | 285,724.984 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 60.09 | 8312.5 | 34,584 |
| 512×512 noise | 2900.8 | 61,267 | 544.3 |
| 512×512 pattern | 2018.9 | 174,225 | 823.1 |
| 640×480 noise | 2915.1 | 21,592 | 447.3 |
| 1024×1024 noise | 7159.8 | 555,910 | 182.5 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 34.11 | 3871.0 | 2.05 | 28.03 | 1.32 | 7.20 |
| 512×512 noise | 1187.3 | 50,819 | 4.94 | 40.41 | 4.22 | 10.47 |
| 512×512 pattern | 1340.2 | 101,889 | 5.00 | 40.35 | 4.28 | 10.47 |
| 640×480 noise | 2307.9 | 18,744 | 3.85 | 32.52 | 3.11 | 9.22 |
| 1024×1024 noise | 5599.8 | 333,814 | 14.00 | 77.84 | 13.28 | 20.22 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 36,864 | 36,864 | 6 / 0 | 37,424 | 40 |
| 512×512 noise | 786,432 | 2,359,296 | 2,359,296 | 6 / 0 | 2,359,856 | 40 |
| 512×512 pattern | 786,432 | 2,359,296 | 2,359,296 | 6 / 0 | 2,359,856 | 40 |
| 640×480 noise | 921,600 | 589,824 | 589,824 | 527 / 2 | 1,064,928 | 40 |
| 1024×1024 noise | 3,145,728 | 9,437,184 | 9,437,184 | 6 / 0 | 9,437,744 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 208.1 | 405.3 | 34.11 | 0 | 100.01% | 1729 | 0 | 0 |
| 512×512 noise | 4594.5 | 408.2 | 1187.3 | 0 | 100.01% | 27 | 0 | 0 |
| 512×512 pattern | 2812.6 | 617.3 | 1340.2 | 0 | 99.93% | 41 | 0 | 1 |
| 640×480 noise | 2910.9 | 393.2 | 2304.4 | 3.50 | 100.01% | 22 | 1 | 0 |
| 1024×1024 noise | 11,412 | 547.6 | 5599.8 | 0 | 100.01% | 9 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.05 | 1.28 | 132 | 0 |
| 512×512 noise | 2.62 | 4.94 | 4.17 | 132 | 0 |
| 512×512 pattern | 2.68 | 5.00 | 4.23 | 132 | 0 |
| 640×480 noise | 2.75 | 3.85 | 3.05 | 132 | 0 |
| 1024×1024 noise | 4.93 | 14.00 | 13.23 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 678.9 | 787.1 | 701.7 | 29.66 | yes |
| 512×512 noise | 24,058 | 31,454 | 24,230 | 41.93 | yes |
| 512×512 pattern | 23,544 | 84,460 | 30,707 | 41.94 | yes |
| 640×480 noise | 7888.4 | 9174.2 | 7901.9 | 33.97 | yes |
| 1024×1024 noise | 126,230 | 174,118 | 133,064 | 79.48 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust interleaves all four Haar subbands in one buffer and reverses the filtering order during reconstruction to match PyWavelets. Directly subtracting the image mean can change rounding when many coefficients tie at the median. The second decomposition keeps only the low-frequency band and compacts it into the same buffer at each level.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-whash/blob/main/LICENSE).
