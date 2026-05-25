# oblivious_transfer

Simple Implementation of 1-of-2 Oblivious Transferxxxx

## Setup

```sh
cargo test
```

## Current modules

- `src/x25519.rs`: X25519 keypair generation, public-key export, and HKDF-SHA256 key derivation.

The `context` argument in `derive_shared_key` is intentionally explicit so each OT session can bind its derived keys to a transcript/session id.
