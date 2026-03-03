# Coding Standards

## Rust Style

- Edition: Rust 2021.
- Use explicit, readable types in public APIs.
- Keep functions cohesive and deterministic.
- Use `snake_case` naming for functions and fields.

## Error Handling

- Return `ThunderStoreError` for fallible public functions.
- Keep error messages concise and context-rich.
- Avoid `unwrap`/`expect` outside tests.

## Networking and Security

- Treat all inputs as untrusted.
- Validate method and URL inputs before dispatch.
- Enforce HTTPS for absolute URL requests.
- Avoid exposing sensitive runtime details in errors/logs.

## Serialization and Contracts

- Keep stable response contracts in `src/types.rs`.
- Preserve compatibility when possible; document breaking changes.

## Documentation

- Add doc comments for exported functions and key types.
- Document intent and constraints where behavior is non-obvious.
