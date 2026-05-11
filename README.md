# sha2-kcmvp

A pure-Rust SHA-2 implementation. Passed KCAVP, the algorithm-validation toolkit of Korea's KCMVP scheme.

## Features

- **SHA-224 / SHA-256 / SHA-384 / SHA-512** — FIPS 180-4
- **Streaming API** — `new()` → `update(&[u8])` (call as many times as you like) → `finalize() -> [u8; N]`
- **One-shot helpers** — `sha256(data)`, `sha512(data)`, etc.
- **Zero external dependencies** — just `std` (clean source for KCMVP code review)
- **Hard-coded constants** — round constants K and initial H taken straight from FIPS 180-4 §4.2.2 / §4.2.3
- **Length counter** — `u64` for SHA-256, `u128` for SHA-512; effectively unbounded in practice
- **33 tests** — FIPS 180-4 appendix KATs, empty input, single-block boundary, chunked `update`, and one-shot/streaming agreement

## KCAVP validation

This module clears the SHA-2 portion of the KCAVP test suite distributed by Korea's National Security Research Institute (NSR) — 12 SHAVS categories (SHA-224/256/384/512 across short / long message / Monte Carlo).

> **The certificate image will be added at `docs/kcavp-certificate.png`.**
> Drop the file at that path and it will render in the section below.

<!-- ![KCAVP certificate](docs/kcavp-certificate.png) -->

## Usage

```toml
# Cargo.toml
[dependencies]
sha2-kcmvp = { git = "https://github.com/jimbo111/sha2-kcmvp" }
```

```rust
use sha2_kcmvp::{sha256, Sha256};

// One-shot
let digest = sha256(b"hello world");
assert_eq!(digest.len(), 32);

// Streaming
let mut h = Sha256::new();
h.update(b"hello ");
h.update(b"world");
let digest2 = h.finalize();

assert_eq!(digest, digest2);
```

## Build and test

```bash
cargo build --release
cargo test           # 33/33 passing
```

## License

MIT.
