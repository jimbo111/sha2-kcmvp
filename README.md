# sha2-kcmvp

A pure-Rust SHA-2 implementation. Passed KCAVP, the algorithm-validation toolkit of Korea's KCMVP scheme.

## Features

- **SHA-224 / SHA-256 / SHA-384 / SHA-512** — FIPS 180-4
- **Streaming API** — `new()` → `update(&[u8])` (call as many times as you like) → `finalize() -> [u8; N]`
- **One-shot helpers** — `sha256(data)`, `sha512(data)`, etc.
- **Zero external dependencies** — just `std` (clean source for KCMVP code review)
- **Hard-coded constants** — round constants K from FIPS 180-4 §4.2.2 / §4.2.3 and initial hash values from §5.3.2–§5.3.5
- **Length counter** — `u64` for SHA-224 / SHA-256, `u128` for SHA-384 / SHA-512, as FIPS 180-4 specifies
- **State wipe on drop** — every hasher zeroizes its chaining value and buffered input when dropped (including after `finalize`)
- **34 tests** — FIPS 180-4 appendix KATs, empty input, single-block boundary, chunked `update`, and one-shot/streaming agreement

## KCAVP validation

This module clears the SHA-2 portion of the KCAVP test suite distributed by Korea's National Security Research Institute (NSR) — 12 SHAVS categories (SHA-224/256/384/512 across short / long message / Monte Carlo).

> **The certificate image will be added at `docs/kcavp-certificate.png`.**

<!-- ![KCAVP certificate](docs/kcavp-certificate.png) -->

## Usage

```toml
# Cargo.toml
[dependencies]
sha2-kcmvp = { git = "https://github.com/jimbo111/sha2-kcmvp" }
```

For reproducible builds, pin the dependency to a commit with `rev = "<commit hash>"`.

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
cargo test           # 34 tests
```

## Security status

- **Not independently audited.** No third-party security review has been done. Report vulnerabilities as described in [SECURITY.md](SECURITY.md).
- **Zeroization is best effort.** The hasher state is wiped on drop, but the message schedule and working variables inside the compression function, and the copy of the hasher moved into `finalize(self)`, are not wiped.
- **Hash only.** This crate provides no HMAC, KDF or password hashing. Do not use a bare hash as a MAC (`SHA-2(key || message)` is open to length extension).
- No hardware acceleration (SHA-NI / ARMv8 SHA2) is used. Source comments are mostly in Korean.

## License

MIT.
