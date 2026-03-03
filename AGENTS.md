# AGENTS.md

Guidance for coding agents working in this repository.

## Scope

`thunderstore-api` is a standalone Rust library crate for ThunderStore REST and ZIP metadata workflows.

## Core Commands

```bash
cargo check
cargo test
```

## Design Rules

- Keep public API small and explicit.
- Use `Result<T, ThunderStoreError>` for fallible operations.
- Avoid panic-based control flow.
- Validate all untrusted URL/method/body inputs.
- Keep absolute URL requests HTTPS-only.
- ZIP inspection must remain metadata-only.

## API Contract

Primary exports:

- `request`
- `request_url`
- `inspect_zip_bytes`

Type contracts are in `src/types.rs`; errors are in `src/error.rs`.

## Change Policy

- If public signatures or response fields change, update `README.md` and `ARCHITECTURE.md` in the same change.
- Keep docs aligned with implementation behavior.
