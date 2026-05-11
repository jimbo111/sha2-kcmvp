//! SHA-2 — FIPS 180-4 (SHA-224 / SHA-256 / SHA-384 / SHA-512).
//!
//! See `src/sha2.rs` for the implementation.

pub mod sha2;

pub use crate::sha2::{
    Sha224, Sha256, Sha384, Sha512,
    sha224, sha256, sha384, sha512,
};
