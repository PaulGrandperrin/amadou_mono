---
name: add-rpc-endpoint
description: >-
  Use when adding, modifying, or removing a client/server RPC endpoint across
  crates/common, crates/server, crates/client_lib, client/rust FFI, and Flutter
  providers. Do NOT use for UI-only styling, internal server-only helpers, or
  unrelated dependency bumps.
---

# Add or Modify an RPC Endpoint

Follow this cross-crate checklist in order so wire contracts, server persistence,
Rust client, FFI bridge, and Flutter stay in sync.

## 1. Wire Contract (`crates/common/src/api/`)
1. Define or update the request struct (and return struct/enum if needed) in
   `crates/common/src/api/rpc.rs` and `RpcEnum`. Because the project is
   pre-release, prefer clean breaking changes over migration shims or golden
   byte-vector tests.
2. Implement `RpcTrait` coupling the request struct to its `Ret` type.
3. Add any new phantom markers in `crates/common/src/api/markers.rs` and wrap
   opaque byte payloads in `BytesOf<T>`.
4. Keep `amadou_common_lib` compatible with `wasm32-unknown-unknown`.

## 2. Server Handler & Persistence (`crates/server/src/`)
1. Put database operations on `AppTxn` under `crates/server/src/persistence/app_txn/`
   and return typed outcomes (e.g., `#[must_use]` enums) for expected domain
   cases.
2. Implement `RpcImpl` in `crates/server/src/rpc.rs` and wire the `RpcEnum`
   arm in `Core::api_dispatcher_inner` (`crates/server/src/core.rs`).
3. Ensure every dirty transaction explicitly calls `.commit().await?` or
   `.cancel()`.
4. Return `ServerResult<T>`: keep internal diagnostics in `unexpected_error`
   and expose only a typed `ErrorAction` plus optional localized message in
   `rpc_error`.
5. Keep security-sensitive paths constant-work and keep `Debug`/logs
   secret-free.

## 3. Pure Rust Client (`crates/client_lib/src/`)
1. Add the method to `Client` or `AuthedClient` in
   `crates/client_lib/src/core/client.rs` (must stay `wasm32-unknown-unknown`
   compatible with `--no-default-features`).
2. Add or extend an end-to-end test in `crates/client_lib/tests/client_server.rs`
   using `ApiClientEmbeddedServer`.
3. Optionally expose the call in `crates/client_lib/src/bin/cli.rs` for manual
   testing.

## 4. FFI Bridge (`client/rust/src/`)
1. Add a thin `async` wrapper on `FfiClient` or `FfiAuthedClient` in
   `client/rust/src/ffi/mod.rs` returning `Result<..., RpcError>`.
2. Never panic across FFI: log `e.eyre_error` with `tracing::error!` and return
   `e.rpc_error`.
3. Add `#[frb(mirror(...))]` declarations in `client/rust/src/mirrors.rs` for
   any newly exposed `amadou_common_lib` types.

## 5. Codegen & Flutter Wiring (`client/`)
1. Run `codegen` in the root dev shell (`flutter_rust_bridge_codegen generate`
   + `dart run build_runner build`). Never edit `client/rust/src/frb_generated.rs`,
   `client/lib/rust_ffi/**`, `*.g.dart`, or `*.freezed.dart`.
2. Call the FFI method from a Riverpod provider under `client/lib/providers/`,
   not inside widget `build()`.

## 6. Verification
Run `check-all` (or `check-rust` and `check-flutter`) in the root dev shell.
