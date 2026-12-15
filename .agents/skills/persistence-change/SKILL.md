---
name: persistence-change
description: >-
  Use when modifying FoundationDB or in-memory persistence backends, key
  layouts, secondary indexes, ring sharding, or transaction methods under
  crates/server/src/persistence/. Do NOT use for HTTP/RPC handler wiring or
  client-side Drift storage.
---

# Persistence & Storage Changes

Follow this checklist when changing traits, backends, key layouts, or domain
indexes under `crates/server/src/persistence/`.

## 1. Keep the Three Layers Separate
- **Low-level backend (`traits.rs`, `fdb/`, `opti_mem_db/`, `pess_mem_db/`):**
  Keep `DbTrait` and `TxnTrait` narrow and behavior-identical across
  FoundationDB and both in-memory fakes.
- **High-level transaction (`high_level_txn.rs`):** Owns `SUBSPACE` (`'d'` in
  debug, `'p'` in release), SipHash ring sharding (`RING_PARAMS` /
  `CUR_RING_VERSION`), tuple key packing, and the `Drop` dirty-transaction
  guard.
- **App transaction (`app_txn/`):** Domain reads/writes and secondary indexes
  (`idx_email.rs`, `idx_matching.rs`, `init.rs`, `debug.rs`). Return typed
  outcomes (e.g., `#[must_use]` enums like `CreateUserRet`) for expected domain
  conflicts.

## 2. Key Layout & Limits
1. The project is pre-release: prefer clean key-layout updates over online
   migration shims or golden byte-vector tests until launch, while keeping key
   encoding deterministic across platforms (explicit endianness / FoundationDB
   tuple packing).
2. Bound every range scan with an explicit `limit`, and stay well within FDB
   limits (5s lifetime, 10 MB affected data, chunking before 1 MB, 10 KB keys,
   100 KB values).
3. Design secondary indexes as conservative supersets followed by exact
   verification.
4. Preserve dev/prod subspace separation and release fail-closed guards (e.g.,
   `drop_database` panicking under `#[cfg(not(debug_assertions))]`).

## 3. Transaction Lifecycle, Retries & Concurrency
1. Every mutating `HighLevelTxn` / `AppTxn` code path must explicitly call
   `.commit().await?` or `.cancel()`; dropping a dirty transaction logs an error
   and panics in `#[cfg(test)]`.
2. Never mix atomic ops with serializable reads on the same key, and never run
   blocking/CPU-heavy work on FDB callbacks.
3. `crates/server/src/persistence/fdb/txn.rs` currently wraps commit errors in
   `eyre::Report` without automatic retries; when adding retry logic or
   `Database::run()`, preserve `FdbError::is_retryable()`, handle
   `MaybeCommitted` idempotently (generate IDs outside retries), and set
   explicit timeouts and retry limits.

## 4. Tests & Verification
1. If changing `DbTrait` / `TxnTrait` behavior, add a conformance test to
   `duplicate_tests!` in `crates/server/src/persistence/traits.rs` so it runs on
   both `OptiMemDb` and `PessMemDb` under both `mono` (`current_thread`) and
   `multi` (`multi_thread`) Tokio runtimes.
2. Add unit tests in `crates/server/src/persistence/high_level_txn.rs` or
   `crates/server/src/persistence/app_txn/` for new key/index logic, and update
   `crates/server/src/persistence/app_txn/debug.rs` if introducing new
   inspectable key prefixes.
3. Run `check-rust` in the root dev shell.
