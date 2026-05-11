# sha2-kcmvp

순수 Rust로 작성한 SHA-2 구현체. 한국 KCMVP의 알고리즘 시험 도구인 KCAVP 채점을 통과했습니다.

A pure-Rust SHA-2 implementation. Passed KCAVP, the algorithm-validation toolkit of Korea's KCMVP scheme.

---

## 한국어

### 특징

- **SHA-224 / SHA-256 / SHA-384 / SHA-512** — FIPS 180-4 표준 구현
- **스트리밍 API** — `new()` → `update(&[u8])` (여러 번 가능) → `finalize() -> [u8; N]`
- **일회성 함수** — `sha256(data)`, `sha512(data)` 등 한 줄 호출
- **외부 의존성 0개** — 표준 라이브러리만 사용 (KCMVP 소스코드 심사 대비)
- **하드코딩 상수** — 라운드 상수 K, 초기값 H 모두 FIPS 180-4 §4.2.2 / §4.2.3 그대로
- **누적 길이 카운터** — SHA-256 은 u64, SHA-512 는 u128. 실 사용에서 길이 한계 사실상 무한
- **테스트 33개** — FIPS 180-4 부록 KAT + 빈 입력 / 1블록 경계 / 다중 update / 일회성 함수 일치성

### KCAVP 인증

국가보안기술연구소(NSR)가 배포하는 KCAVP 시험 도구로 SHA-2 항목 채점을 통과했습니다 — SHAVS 12개 카테고리 (SHA-224/256/384/512 × 짧은/긴 메시지 / 몬테카를로).

> **인증서 사진은 `docs/kcavp-certificate.png` 경로에 추가할 예정입니다.**
> 해당 경로에 이미지 파일을 두면 아래 섹션에 자동으로 표시됩니다.

<!-- ![KCAVP 인증서](docs/kcavp-certificate.png) -->

### 사용 예

```toml
# Cargo.toml
[dependencies]
sha2-kcmvp = { git = "https://github.com/jimbo111/sha2-kcmvp" }
```

```rust
use sha2_kcmvp::{sha256, Sha256};

// 일회성 함수
let digest = sha256(b"hello world");
assert_eq!(digest.len(), 32);

// 스트리밍 API
let mut h = Sha256::new();
h.update(b"hello ");
h.update(b"world");
let digest2 = h.finalize();

assert_eq!(digest, digest2);
```

### 빌드 및 테스트

```bash
cargo build --release
cargo test           # 33/33 통과
```

### 라이선스

MIT 라이선스.

---

## English

### Features

- **SHA-224 / SHA-256 / SHA-384 / SHA-512** — FIPS 180-4
- **Streaming API** — `new()` → `update(&[u8])` (call as many times as you like) → `finalize() -> [u8; N]`
- **One-shot helpers** — `sha256(data)`, `sha512(data)`, etc.
- **Zero external dependencies** — just `std` (clean source for KCMVP code review)
- **Hard-coded constants** — round constants K and initial H taken straight from FIPS 180-4 §4.2.2 / §4.2.3
- **Length counter** — `u64` for SHA-256, `u128` for SHA-512; effectively unbounded in practice
- **33 tests** — FIPS 180-4 appendix KATs, empty input, single-block boundary, chunked `update`, and one-shot/streaming agreement

### KCAVP validation

This module clears the SHA-2 portion of the KCAVP test suite distributed by Korea's National Security Research Institute (NSR) — 12 SHAVS categories (SHA-224/256/384/512 across short / long message / Monte Carlo).

> **The certificate image will be added at `docs/kcavp-certificate.png`.**
> Drop the file at that path and it will render in the section below.

<!-- ![KCAVP certificate](docs/kcavp-certificate.png) -->

### Usage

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

### Build and test

```bash
cargo build --release
cargo test           # 33/33 passing
```

### License

MIT.
