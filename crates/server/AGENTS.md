# Server & Persistence Rules

## Security, Contracts & Safety Defaults
- **Permanent contracts:** Never mutate or reorder existing Borsh discriminants (`amadou_common_lib`), storage key layouts, or ring versions; append new versions instead. Use explicit versioning and endianness, and design keys and indexes for online migration and even load distribution.
- **Constant-work security:** Never optimize constant-work security paths into lazy short-circuit branches.
- **Errors & domain outcomes:** Model expected domain outcomes as typed `#[must_use]` values. Never leak internal diagnostics (`unexpected_error`) to clients; return only a sparse `ErrorAction` plus optional localized message, and one uniform opaque error for malformed requests.
- **Fail-closed defaults:** Preserve dev/prod subspace separation (`SUBSPACE`), and gate dev shortcuts and destructive operations so release builds fail closed (`#[cfg(not(debug_assertions))]`).

## Persistence, Bounds & Conformance
- **Transaction lifecycles:** Every mutating `HighLevelTxn` / `AppTxn` path must explicitly call `.commit().await?` or `.cancel()`; never weaken or bypass the `Drop` dirty-transaction guard.
- **Bounds & indexes:** Never leave a request, range scan (`limit`), or shutdown path unbounded. Keep secondary-index and fast-path approximations conservative supersets followed by exact verification.
- **Layering & fakes:** Keep low-level backends (`DbTrait`/`TxnTrait`), `HighLevelTxn`, and `AppTxn` separated; isolate external I/O behind narrow traits with behavior-faithful in-memory fakes.
- **Conformance testing:** Verify backend changes with shared concurrency/conflict conformance suites (`duplicate_tests!`) on both single- and multi-threaded Tokio runtimes.
