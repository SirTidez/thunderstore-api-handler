# Architecture

## Overview

`thunderstore-api` is a thin Rust client for ThunderStore REST requests plus ZIP metadata inspection.

## Module Layout

- `src/lib.rs`: request execution pipeline, absolute URL support, ZIP inspection.
- `src/types.rs`: response and ZIP metadata contract types.
- `src/error.rs`: `ThunderStoreError` definition.

## Data Flow

1. Caller provides method/path or absolute URL, plus optional query/body.
2. Input is validated (`method` parse, URL parse, HTTPS enforcement for absolute URLs).
3. `reqwest` sends request with standard accept/user-agent headers.
4. Response is normalized into `ThunderStoreResponse` with bytes and metadata.
5. ZIP metadata can be derived from bytes with `inspect_zip_bytes`.

## Key Decisions

- Both path-based and absolute URL request flows share a common execution path.
- Compression support is enabled (gzip, brotli, deflate) for broad endpoint compatibility.
- ZIP behavior is metadata-only to avoid extraction side effects.

## Stability Expectations

- Preserve function names and response field semantics.
- Any contract-breaking change requires matching documentation updates.
