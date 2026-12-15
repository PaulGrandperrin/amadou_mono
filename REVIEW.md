# Review Rubric: Architecture, Security & Maintainability

Run this checklist in a **fresh, read-only review pass** (ideally cross-family: Opus reviewing Gemini, or Gemini reviewing Opus) against `git diff` before committing non-trivial changes.

## 1. Green-Test Traps & Hindsight Simplification
- **Half-finished migrations:** Did the diff leave old code paths, direct `print`/legacy APIs, or dual conventions alive alongside the new path?
- **Cosmetic wrapper shells:** Did it wrap tightly coupled code in a new helper or adapter instead of decoupling the root cause?
- **Uncovered path omissions:** Are non-happy paths, error variants, and edge-case branches implemented and tested, or silently skipped?
- **Collateral over-refactors:** Did it pull unrelated files or abstractions into a feature/fix diff, or introduce speculative abstractions / single-use indirection that should be stripped?
- **Green-CI error swallowing:** Were any static-analysis warnings cleared by narrowing, swallowing, or dropping documented error propagation instead of fixing the underlying defect?

## 2. Types, Capabilities & Lifecycles
- Are invariants, security rules, and shared behavior encoded in the type system (newtypes, typestates, private marker types, module visibility, enums, traits, consuming `self` transitions) so unvalidated states, cross-purpose misuse, and use-after-finish are unrepresentable?
- Where cleanup cannot be enforced statically, does the type fail loudly in tests (`Drop` assertions, `#[must_use]`)?
- Are paired contracts (request/response, before/after state tokens) coupled statically?

## 3. Security, Contracts & Error Separation
- Do security-sensitive paths preserve constant-work behavior instead of introducing lazy short-circuit branches?
- Are `Debug` implementations, logs, and errors free of secrets, keys, and tokens?
- Are keys domain-separated and primitives misuse-resistant?
- Are expected domain outcomes modeled as typed values rather than stringly-typed errors?
- Are internal error diagnostics strictly separated from sparse client-facing errors (`ErrorAction` + optional localized message; uniform opaque error for malformed requests)?
- While pre-release, did the diff avoid unnecessary wire/storage migration shims while keeping explicit endianness and clean versioning hooks?

## 4. Layering, Bounds & Stack Boundaries
- Are vertical layers narrow, with explicit control flow, static dispatch, and streaming iterators preferred over dynamic or macro magic?
- Is work bounded on every request, scan (`limit`), and shutdown path, with secondary indexes as conservative supersets followed by exact verification?
- **Rust / FDB:** No blocking CPU/IO in async, no locks held across `.await`, no panics across FFI, FDB physical limits respected, retryable errors and idempotency preserved when retries exist.
- **Flutter / FRB:** No domain logic, async calls, or manual `Stream.listen()` in `build()`, no heavy `#[frb(sync)]`, bounded FRB worker concurrency, controllers/timers disposed or hook-managed, high-risk boundaries (auth, secure storage, platform-adaptive UI, FFI error mapping) verified line by line.

## 5. Testability, Safety Defaults & Verification Integrity
- Is external I/O isolated behind narrow traits with behavior-faithful in-memory fakes (not raw mocks) verified by shared concurrency/conflict conformance suites on both single- and multi-threaded runtimes?
- Do dev and prod data stay in separate namespaces (`SUBSPACE`), and do dev shortcuts and destructive operations fail closed in release builds?
- Was any test assertion weakened, error swallowed, or unjustified lint suppression added?
- Are all new shortcuts marked with site-local `TODO`s, workarounds annotated with reason/removal condition/URL, and unchecked prose concise and free of drift?

## 6. Model-Upgrade Harness Pruning (Periodic Audit)
On major model upgrades, audit `AGENTS.md` and `.agents/rules/*.md` into four buckets:
- **Restates code or linter rules:** Delete.
- **Stale or contradictory:** Fix or delete immediately.
- **Mechanically enforceable:** Graduate up the ladder (linter -> `.agents/checks/check_arch.py` or hook -> skill -> prose) and delete the prose once verified.
- **Irreducible gotcha:** Keep terse and negative-framed.
