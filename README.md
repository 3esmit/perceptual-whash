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

## Implementation notes

Rust interleaves all four Haar subbands in one buffer and reverses the filtering order during reconstruction to match PyWavelets. Directly subtracting the image mean can change rounding when many coefficients tie at the median. The second decomposition keeps only the low-frequency band and compacts it into the same buffer at each level.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 16.78 | 28.91 | 60.09 | 3479.7 | 8312.5 | 120.341× | 34,584 |
| 512×512 noise | 1096.4 | 1837.1 | 2900.8 | 50,660 | 61,267 | 27.576× | 544.3 |
| 512×512 pattern | 1104.1 | 1215.0 | 2018.9 | 96,004 | 174,225 | 79.018× | 823.1 |
| 640×480 noise | 1948.4 | 2235.5 | 2915.1 | 17,356 | 21,592 | 7.764× | 447.3 |
| 1024×1024 noise | 4645.7 | 5478.5 | 7159.8 | 285,725 | 555,910 | 52.154× | 182.5 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 34.11 | 3871.0 | 2.05 | 28.03 | 1.32 | 7.20 |
| 512×512 noise | 1187.3 | 50,819 | 4.94 | 40.41 | 4.22 | 10.47 |
| 512×512 pattern | 1340.2 | 101,889 | 5.00 | 40.35 | 4.28 | 10.47 |
| 640×480 noise | 2307.9 | 18,744 | 3.85 | 32.52 | 3.11 | 9.22 |
| 1024×1024 noise | 5599.8 | 333,814 | 14.00 | 77.84 | 13.28 | 20.22 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-whash/blob/353abb6733980c9dee94aa4838eba114efc35584/LICENSE).
