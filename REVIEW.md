# Review Rubric: Architecture, Security & Maintainability

Use this checklist in a fresh, read-only review pass against `git diff` before committing non-trivial changes.

## 1. Types, Capabilities & Lifecycles
- Are invariants, security rules, and shared behavior encoded in the type system (newtypes, typestates, private marker types, module visibility, enums, traits, consuming `self` transitions) so unvalidated states, cross-purpose misuse, and use-after-finish are unrepresentable?
- Where cleanup cannot be enforced statically, does the type fail loudly in tests (`Drop` assertions, `#[must_use]`)?
- Are paired contracts (request/response, before/after state tokens) coupled statically?

## 2. Security, Contracts & Error Separation
- Do security-sensitive paths preserve constant-work behavior instead of introducing lazy short-circuit branches?
- Are `Debug` implementations, logs, and errors free of secrets, keys, and tokens?
- Are keys domain-separated and primitives misuse-resistant?
- Are expected domain outcomes modeled as typed values rather than stringly-typed errors?
- Are internal error diagnostics strictly separated from sparse client-facing errors (typed recovery action plus optional localized message; one uniform opaque error for malformed requests)?
- Do wire formats (Borsh) and storage layouts preserve cross-platform compatibility (explicit versioning, append-only enum discriminants, explicit endianness)?

## 3. Layering, Bounds & Resource Lifecycles
- Are vertical layers narrow, with explicit control flow, static dispatch, and streaming iterators preferred over dynamic or macro magic?
- Is work bounded on every request, scan, and shutdown path?
- Are index/fast-path approximations conservative supersets followed by exact verification?
- In Rust: no blocking CPU/IO in async, no locks held across `.await`, no panics across FFI.
- In Flutter/Dart: no business logic or manual `Stream.listen()` in `build()`, all controllers/subscriptions disposed (or managed via `flutter_hooks`), `context.mounted` checked after `await`.

## 4. Testability, Safety Defaults & Verification Integrity
- Is external I/O isolated behind narrow traits with behavior-faithful in-memory fakes verified by shared concurrency/conflict conformance suites on both single- and multi-threaded runtimes?
- Do dev and prod data stay in separate namespaces, and do dev shortcuts and destructive operations fail closed in release builds?
- Was any test assertion weakened, unit under test mocked out, error swallowed, or unjustified `#[allow]` / `// ignore:` added to get a green check?
- Did the diff leave the codebase simpler and more consistent, with no speculative abstractions or stale unchecked prose?
