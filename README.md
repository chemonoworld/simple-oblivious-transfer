# oblivious_transfer

Simple implementation of 1-of-2 Oblivious Transfer over secp256k1.

## Setup

```sh
cargo test
```

## Current modules

- `src/secp256k1.rs`: secp256k1 keypair generation, compressed SEC1 public-key export, and HKDF-SHA256 key derivation.

The `context` argument in `derive_shared_key` is intentionally explicit so each OT session can bind its derived keys to a transcript/session id.
