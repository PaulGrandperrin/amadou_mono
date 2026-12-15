# Domain & Architecture Glossary

Maps project concepts to their canonical types and modules so prompts, ADRs, and code stay aligned.

| Term | Canonical Symbol / Location | Role |
| :--- | :--- | :--- |
| **Typed byte wrapper** | `BytesOf<T>` (`crates/common/src/newtypes/bytes_of.rs`) | Phantom-typed byte buffer preventing cross-purpose byte misuse. |
| **Pack / Seal pipeline** | `Packable`, `Sealable`, `AeadBox` (`crates/common/src/crypto/`) | Borsh serialization (`Packable`) followed by domain-typed AEAD sealing (`Sealable`). |
| **Wire RPC contract** | `Request`, `RpcEnum`, `RpcTrait` (`crates/common/src/api/rpc.rs`) | Borsh client/server RPC definitions statically coupling requests to `Ret` types (append-only once in production). |
| **Client-facing error** | `Response<T>`, `RpcError`, `ErrorAction` (`crates/common/src/api/error_response.rs`) | Sparse client recovery action + optional localized message, separated from internal `ServerError::unexpected_error`. |
| **Server RPC handler** | `Core`, `RpcImpl` (`crates/server/src/core.rs`, `rpc.rs`) | Dispatches `RpcEnum`, logs internal errors, and maps to `Response`. |
| **Storage backend traits** | `DbTrait`, `TxnTrait` (`crates/server/src/persistence/traits.rs`) | Narrow KV/transaction abstraction implemented by `FdbDb`, `OptiMemDb`, and `PessMemDb` with shared `duplicate_tests!` conformance. |
| **High-level transaction** | `HighLevelTxn<T>` (`crates/server/src/persistence/high_level_txn.rs`) | Owns dev/prod `SUBSPACE` (`'d'`/`'p'`), SipHash ring sharding (`RING_PARAMS`), tuple packing, and dirty-transaction `Drop` guard. |
| **Application transaction** | `AppTxn<T>` (`crates/server/src/persistence/app_txn/`) | Domain persistence operations and secondary indexes (`idx_email`, `idx_matching`, `debug`). |
| **Pure Rust client** | `Client<A>`, `AuthedClient<A>` (`crates/client_lib/src/core/client.rs`) | Protocol, crypto, and session logic; `--no-default-features` targets `wasm32-unknown-unknown`. |
| **FFI bridge** | `FfiClient`, `FfiAuthedClient` (`client/rust/src/ffi/mod.rs`) | Thin async `flutter_rust_bridge` wrapper generating `client/rust/src/frb_generated.rs` and `client/lib/rust_ffi/`. |
