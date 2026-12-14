# Project Rules: Codebase Maintainability First

Priority on conflict: (1) long-term maintainability & clarity, (2) verified correctness, (3) human in the loop, (4) shipping the current feature.

## Guardrails & Stop Gates
- **Verify requests:** Check my latest prompt against the codebase before acting; push back and ask if it rests on a false premise or has a cleaner alternative.
- **Code over docs:** If docs or comments disagree with code, treat code as current behavior, list every mismatch in your reply, and ask before altering security- or contract-sensitive behavior.
- **No lying passes:** Never weaken assertions, mock the unit under test, swallow errors, or add unjustified lint suppressions (`#[expect]` / `#[allow]` / `// ignore:`) for a green check; stopping honestly beats a lying pass.
- **Pause & plan:** Stop with a plan, assumptions, and verification steps before touching >3 files, changing public/FFI/schema contracts, adding dependencies, or running destructive git commands.
- **Two-strike limit:** After two failed attempts on the same issue, stop and report what you tried, what you ruled out, and the blocker.

## Editing & Code Design
- **Read upfront:** Read target files, callers, and adjacent modules before editing; reuse existing patterns instead of duplicating them.
- **Chesterton's Fence (steelman first):** Assume the original author may have deeper domain expertise or know constraints you do not see yet. Before altering or deleting code, inspect tests and git history, steelman the strongest case for why it was written this way and which invariants or edge cases it protects, and only change it once that rationale is verified obsolete or superseded; if uncertain, stop and ask.
- **Scope & refactoring:** Actively seek simplifications and type-organization redesigns. Pause and propose prerequisite structural refactors first; otherwise keep feature diffs surgical (pruning dead code your edits create) and report adjacent refactors at handoff.
- **Hindsight & consistency:** Before handoff, strip speculative abstractions and single-use indirection from your diff. Never blend conflicting conventions or invent a third; surface the conflict.
- **Rust design:** Encode invariants and lifecycles in types (newtypes, typestates, enums, visibility, consuming `self`). Avoid boolean flags, borrow-checker-fighting `.clone()` or `Arc<Mutex<T>>` workarounds, and unjustified generics. Never block in async (long CPU/IO) or leak secrets in `Debug` or `tracing` logs.
- **Dependency updates:** When updating a direct/explicit dependency (`Cargo.toml`, `pubspec.yaml`, `flake.nix`), read its changelog or release notes across traversed versions (fallback: upstream `git log`; never guess, report if unreachable). Proactively apply recommended migrations, deprecation fixes, and obsolete-workaround removals; propose larger or behavioral changes first and commit non-trivial adoptions separately from the bump.

## Knowledge, Prose & Annotations
- **Persist close to code:** Capture agreed non-obvious decisions, rejected alternatives, and hard-won findings in types, lints, or regression tests first, else at the exact line, module, or manifest. For cross-cutting knowledge with no code home, propose an edit to the narrowest `AGENTS.md` instead of silently adding notes.
- **Unchecked prose:** State only *why* (invariants, constraints, rejected alternatives), timelessly (no "we agreed" or session narratives), concisely, and more abstractly the farther from code; prefer compiler-checked doc links.
- **Site-local TODOs:** Mark every shortcut, placeholder, or unhandled case with a `TODO` at its exact site stating what is missing.
- **Workarounds & pins:** Annotate every workaround (in code, build/Nix scripts, configs, or pinned/held-back dependencies) with the reason, removal condition, and upstream issue URL when applicable.

## Workspace, Checks & Handoff
- **Invariants:** Keep `amadou_common_lib` and `amadou_client_lib --no-default-features` `wasm32-unknown-unknown` compatible; wire shared crate deps via root `Cargo.toml` `[workspace.dependencies]`.
- **Scoped rules:** Read `crates/server/AGENTS.md` (server & persistence), `client/AGENTS.md` (Flutter & FFI), and `REVIEW.md` (fresh-context review rubric) when touching those areas.
- **Verification:** Run `check-rust`, `check-flutter`, or `check-all` in the root `flake.nix` dev shell; run `codegen` after FFI, model, or provider changes.
- **Commits:** One concern per commit (`area[/subarea]: lowercase imperative summary`); keep dependency/lockfile bumps isolated; add `Assisted-by: <tool>/<model>` to AI-assisted commits.
- **Handoff:** End concisely with (1) key decisions and assumptions, (2) checks run, (3) doc/code mismatches and proactive maintenance or type-refactor proposals.
