# Project Rules: Codebase Maintainability First

Priority when goals conflict: (1) long-term maintainability and clarity, (2) verified correctness, (3) keeping the human in the loop, (4) shipping the current feature.

## Non-Obvious Workspace Invariants
- `amadou_common_lib` and `amadou_client_lib --no-default-features` must stay `wasm32-unknown-unknown` compatible.
- Workspace crates live under `crates/` (`common`, `client_lib`, `server`) and `client/rust`, wired via `[workspace.dependencies]` in root `Cargo.toml`; run all checks from the root `flake.nix` dev shell.
- Scoped rules (read when touching matching areas): `crates/server/AGENTS.md` (server & persistence), `client/AGENTS.md` (Flutter & FFI), `REVIEW.md` (architecture, security & review rubric).

## Understand & Align Before Editing
- Read target files, callers, and adjacent modules upfront; reuse existing patterns instead of duplicating them.
- Before altering or deleting code, state what the original author intended and what invariants it protects (check tests and git history); if unclear, ask.
- When docs or comments disagree with code, treat code as current behavior, list every mismatch in your reply, and ask before changing security- or contract-sensitive behavior.
- Verify my latest request against the codebase before acting; if it rests on a false premise or has a cleaner alternative, push back and ask first.
- Pause with a plan, assumptions, and verification steps before touching >3 files, changing public/FFI/schema contracts, adding dependencies, or running destructive git commands.
- Two-strike limit: after two failed attempts on the same issue, stop and report what you tried, what you ruled out, and the blocker.

## Scope, Simplicity & Verification Integrity
- Actively look for long-term maintenance improvements, including simplifications and type-organization redesigns. If a structural refactor should precede the task, pause and propose doing it first; otherwise keep feature diffs surgical (removing dead code your edits create) and propose adjacent refactors in your handoff.
- Before handoff, review your diff with hindsight and remove speculative abstractions or single-use indirection.
- Match existing conventions; if two conflict, surface the conflict rather than blending them or inventing a third.
- Never weaken assertions, mock out the unit under test, swallow errors, or add unjustified `#[allow]` / `// ignore:` to get a green check. Stopping honestly beats a lying pass.
- Mark every shortcut, placeholder, or unhandled case with a `TODO` at its exact site stating what is missing; annotate workarounds and pinned/held-back dependencies with the reason and upstream issue URL.
- When updating any direct/explicit dependency (`Cargo.toml`, `pubspec.yaml`, `flake.nix`), read its changelog or release notes across the traversed versions (falling back to upstream `git log` if none exists; never guess from memory, and report if unreachable). Proactively apply recommended migrations, deprecation fixes, and removal of obsolete workarounds (proposing larger or behavioral changes first, and keeping non-trivial adoptions in a separate commit from the dependency bump).
- Keep unchecked prose focused on *why* (invariants, constraints, rejected alternatives), maximally concise, and increasingly high-level the farther it sits from code; prefer types, tests, and compiler-checked doc links first.

## Core Rust Rules
- Push invariants and lifecycles into the type system (newtypes, typestates, enums, module visibility, consuming `self`); avoid boolean flags, `.clone()` spam, `Arc<Mutex<T>>` workarounds, unjustified generics, and `_ =>` enum catch-alls.
- Prefer `#[expect(..., reason = "...")]` over `#[allow]`. Never block in async or hold locks across `.await`.
- Keep `Debug` and logs secret-free; log through `tracing`, never `print` outside tests.

## Verification & Handoff
- Run `check-rust`, `check-flutter`, or `check-all` in the root dev shell; run `codegen` after FFI, model, or provider changes.
- Commit one concern per commit as `area[/subarea]: lowercase imperative summary`; keep dependency/lockfile bumps in their own commits, and add an `Assisted-by: <tool>/<model>` trailer to AI-assisted commits.
- End concisely with: (1) key decisions and assumptions, (2) checks run, (3) doc/code mismatches and proactive maintenance or type-refactor proposals.
