# Server & Persistence Rules

## Security, Contracts & Safety Defaults
- **Wire & storage design (pre-release):** Because the project is in early development, do not add data-migration paths, legacy format shims, or golden byte-vector tests yet; prefer clean breaking updates until launch. Still design wire structs (`crates/common/src/api/rpc.rs`) and storage keys with explicit endianness, clear versioning hooks, and even load distribution so post-launch compatibility is straightforward. `[review]`
- **Constant-work security:** Never optimize constant-work security paths into lazy short-circuit branches. `[review]`
- **Errors & domain outcomes:** Model expected domain outcomes as typed `#[must_use]` values. Never leak internal diagnostics (`unexpected_error`) to clients; return only a sparse `ErrorAction` plus optional localized message, and one uniform opaque error for malformed requests. `[review]`
- **Fail-closed defaults:** Preserve dev/prod subspace separation (`SUBSPACE`), and gate dev shortcuts and destructive operations so release builds fail closed (`#[cfg(not(debug_assertions))]`). `[review]`

## Persistence, FoundationDB & Conformance
- **Layering & fakes:** Keep low-level backends (`DbTrait`/`TxnTrait`), `HighLevelTxn`, and `AppTxn` separated; isolate external I/O behind narrow traits with behavior-faithful in-memory fakes. Keep domain transaction logic runtime-agnostic where feasible (prefer `BTreeMap` and injected time/RNG) so deterministic simulation stays viable. `[review]`
- **Transaction lifecycles:** Every mutating `HighLevelTxn` / `AppTxn` path must explicitly call `.commit().await?` or `.cancel()`; never weaken or bypass the `Drop` dirty-transaction guard. `[review]`
- **FoundationDB invariants:** Never exceed FDB limits (5s lifetime, 10 MB affected data; chunk well before 1 MB; 10 KB keys; 100 KB values), never run blocking/CPU-heavy work on FDB callbacks, and never mix atomic ops with serializable reads on the same key. Note that `crates/server/src/persistence/fdb/txn.rs` currently wraps commit errors in `eyre::Report` without automatic retries; when adding retry logic or `foundationdb::Database::run()`, never write manual retry loops: preserve `FdbError::is_retryable()`, handle `MaybeCommitted` idempotently (generate IDs outside retries), and configure explicit transaction timeouts and retry limits. `[review]`
- **Bounds & indexes:** Never leave a request, range scan (`limit`), or shutdown path unbounded. Keep secondary-index and fast-path approximations conservative supersets followed by exact verification. `[review]`
- **Conformance testing:** Verify backend changes with shared concurrency/conflict conformance suites (`duplicate_tests!`) on both single- and multi-threaded Tokio runtimes. `[review]`
- **Workflow checklists:** Follow `.agents/skills/persistence-change/SKILL.md` for persistence/index/key-layout edits and `.agents/skills/add-rpc-endpoint/SKILL.md` for cross-crate RPC changes.
