---
trigger: glob
globs: "**/*.rs"
description: Reusable Rust type-design, panic, async, error, and logging guardrails.
---

# Rust Design Rules

- **Type-driven invariants:** Encode invariants, security rules, and lifecycles in types (newtypes, typestates, private markers, enums, module visibility, consuming `self` transitions) so unvalidated states, cross-purpose misuse, and use-after-finish are unrepresentable. `[review]`
- **Anti-patterns:** Never use boolean flags where enums or newtypes fit, borrow-checker-fighting `.clone()` or `Arc<Mutex<T>>` workarounds, or unjustified generics. `[lint: clippy::redundant_clone]` `[lint: clippy::clone_on_ref_ptr]` `[review]`
- **Panic, `unsafe`, and suppression hygiene:** Never add `unsafe` blocks, `dbg!()`, `todo!()`, or non-test `.unwrap()`/`.expect()` without an explicit `#[expect(..., reason = "...")]` justifying the invariant (or a `TODO` for deferred cleanup). Never use `#[allow(...)]` or unreasoned suppressions. `[lint: rust::unsafe_code]` `[lint: clippy::unwrap_used]` `[lint: clippy::expect_used]` `[lint: clippy::todo]` `[lint: clippy::dbg_macro]` `[lint: clippy::allow_attributes]`
- **Async & error hygiene:** Never block an async executor with long CPU/IO work or hold locks across `.await`. Preserve root error causes when mapping errors, and test every documented `Err(...)` contract rather than only the happy path. `[lint: clippy::await_holding_lock]` `[lint: clippy::map_err_ignore]` `[review]`
- **Secrets & logging:** Never leak secrets, keys, or tokens in `Debug` implementations, error strings, or `tracing` logs. `[review]`
