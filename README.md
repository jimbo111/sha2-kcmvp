<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
  <img alt="sha2-kcmvp: SHA-224, SHA-256, SHA-384 and SHA-512" src=".github/assets/banner-light.svg" width="100%">
</picture>

sha2-kcmvp is a pure-Rust implementation of the SHA-2 hash functions SHA-224, SHA-256, SHA-384 and SHA-512 from FIPS 180-4. It has no external dependencies, so the whole implementation is one source file that can be read for code review. It offers a streaming API and one-shot functions, and is meant for projects that build on Korea's KCMVP scheme.

> [!WARNING]
> This code is not independently audited. No third-party security review has been done.
>
> Passed KCAVP, the algorithm-validation toolkit of Korea's KCMVP scheme. This module clears the SHA-2 portion of the KCAVP test suite distributed by Korea's National Security Research Institute (NSR) — 12 SHAVS categories (SHA-224/256/384/512 across short / long message / Monte Carlo). The certificate image will be added at `docs/kcavp-certificate.png`.
>
> The KCAVP test vectors are not included in this repository.

## Algorithms

| Algorithm | Standard | Digest | Block | Length counter | API |
|---|---|---|---|---|---|
| SHA-224 | FIPS 180-4 §6.3 | 28 bytes | 64 bytes | `u64` | `Sha224`, `sha224` |
| SHA-256 | FIPS 180-4 §6.2 | 32 bytes | 64 bytes | `u64` | `Sha256`, `sha256` |
| SHA-384 | FIPS 180-4 §6.5 | 48 bytes | 128 bytes | `u128` | `Sha384`, `sha384` |
| SHA-512 | FIPS 180-4 §6.4 | 64 bytes | 128 bytes | `u128` | `Sha512`, `sha512` |

The round constants K (FIPS 180-4 §4.2.2 and §4.2.3) and the initial hash values (§5.3.2 to §5.3.5) are hard-coded. Each hasher type has `new()` (also `Default`), `update(&[u8])`, which you can call any number of times with any chunk size, and `finalize(self) -> [u8; N]`. The hasher types implement `Clone`, so you can fork a partly absorbed state.

## Install

The crate is not on crates.io. Add it as a git dependency pinned to a commit:

```toml
[dependencies]
sha2-kcmvp = { git = "https://github.com/jimbo111/sha2-kcmvp", rev = "<commit>" }
```

Replace `<commit>` with the commit hash you have reviewed. The crate does not set `rust-version`. It uses edition 2021, which needs Rust 1.56 or later.

## Usage

```rust
use sha2_kcmvp::{sha256, Sha256, Sha512};

fn main() {
    // One-shot: FIPS 180-4 example "abc".
    let digest: [u8; 32] = sha256(b"abc");
    assert_eq!(digest[..4], [0xba, 0x78, 0x16, 0xbf]);

    // Streaming: call update as often as needed, then finalize (consumes the hasher).
    let mut h = Sha256::new();
    h.update(b"a");
    h.update(b"bc");
    assert_eq!(h.finalize(), digest);

    // SHA-512 has the same API with a 64-byte output.
    let mut h = Sha512::new();
    h.update(b"abc");
    let d512: [u8; 64] = h.finalize();
    assert_eq!(d512[..4], [0xdd, 0xaf, 0x35, 0xa1]);
}
```

This crate is a hash only. To authenticate a message with a key, use HMAC from a separate crate. Do not use `SHA-2(key || message)` as a MAC.

## Security

| Property | Status |
|---|---|
| Constant time | The compression functions use only additions, rotations, shifts and bitwise logic, and index the K table by round number, so there are no branches or table lookups on message data. Branches depend only on input length. This has not been checked with timing tools. |
| Zeroization | Every hasher wipes its chaining value, buffered input, buffer length and bit counter on drop with volatile writes, including after `finalize`. The message schedule and working variables inside the compression functions, the copy of the hasher moved into `finalize(self)`, and the returned digest are not wiped. |
| Randomness | n/a: hashing uses no randomness. |
| Authentication | n/a: hash functions only. No HMAC, KDF or password hashing is provided. A bare hash is not a MAC; `SHA-2(key \|\| message)` is open to length extension. |
| Unsafe code | One `unsafe` block in `src/sha2.rs`: `core::ptr::write_volatile` in the drop-time wipe, so the compiler cannot remove the zeroing as dead stores. The crate does not declare `#![forbid(unsafe_code)]`. |
| no_std | No. The crate does not declare `#![no_std]`, although the library code (outside tests) uses only `core`. |
| Audit | Not independently audited. |

Known limitations:

- No hardware acceleration (SHA-NI or ARMv8 SHA2 instructions) is used.
- The message length counter wraps silently past the FIPS 180-4 limit (2^64 − 1 bits for SHA-224/256, 2^128 − 1 bits for SHA-384/512).
- Source comments are mostly in Korean.

Report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## Testing

```bash
cargo test
```

All tests are unit tests in `src/sha2.rs`, with the expected digests inline. They cover:

- the FIPS 180-4 example messages for all four algorithms: `"abc"`, the two-block message and one million `'a'` bytes
- the empty message, and a single zero byte for SHA-256
- padding boundaries: 55, 56 and 64 bytes for SHA-224/256, and 111, 112 and 128 bytes for SHA-384/512
- streaming in chunk sizes around the block boundary (such as 1, 63, 64 and 65 bytes for SHA-224/256, and 127, 128 and 129 bytes for SHA-384/512) against the one-shot result
- SHA-224 and SHA-384 output differing from truncated SHA-256 and SHA-512 output
- `Clone` in the middle of a message, and the drop-time wipe of every hasher

A run of `cargo test` today passed 34 tests.

## Related crates

| Crate | What it is | Builds on |
|---|---|---|
| **sha2-kcmvp** (this repository) | SHA-224, SHA-256, SHA-384 and SHA-512 | Standalone |
| [hight-kcmvp](https://github.com/jimbo111/hight-kcmvp) | HIGHT-128 lightweight block cipher | Standalone |
| [aes-kcmvp](https://github.com/jimbo111/aes-kcmvp) | AES with the SP 800-38A modes and GCM | Standalone |
| [kor-block-ciphers](https://github.com/jimbo111/kor-block-ciphers) | AES, ARIA, LEA, SEED and HIGHT block ciphers | Standalone |
| [ctr-drbg-kcmvp](https://github.com/jimbo111/ctr-drbg-kcmvp) | SP 800-90A CTR_DRBG over five block ciphers | kor-block-ciphers |
| [crypto-module-kcmvp](https://github.com/jimbo111/crypto-module-kcmvp) | Cryptographic module targeting KCMVP | Standalone (uses RustCrypto ml-kem, p224, crypto-bigint) |
| [pqc-he-rust](https://github.com/jimbo111/pqc-he-rust) | SLH-DSA signatures and BFV homomorphic encryption | Standalone |

## License

MIT. See [LICENSE](LICENSE).
