---
trigger: always_on
description: Amadou project status, architecture boundaries, verification commands, and 1-hop references.
---

# Amadou Project Rules

- **Pre-release status (no migrations yet):** This project is in early development with no deployed users or persisted production data. Do not add wire/storage migration code paths, backward-compatibility shims, or golden wire/storage byte-vector tests yet; prefer clean breaking changes until launch. `[review]`
- **Cross-stack boundaries:** Rust (`crates/common`, `crates/client_lib`) owns domain logic, crypto, and validation; keep `client/rust` FFI and `client/lib` UI thin. `[check: crate-layers]`
- **Workspace invariants:** Keep `amadou_common_lib` and `amadou_client_lib --no-default-features` compatible with `wasm32-unknown-unknown`, wire shared Rust deps through root `Cargo.toml` `[workspace.dependencies]`, inherit `[lints] workspace = true` in every workspace crate `[check: workspace-lints]`, never hand-edit generated FFI/Dart files `[hook: pre-tool]`, and prefer real contracts or behavior-faithful fakes over raw mocks `[review]`.
- **Verification (root `flake.nix` dev shell):**
  - `check-rust`: fmt, clippy `-D warnings`, wasm32 check, rustdoc, `cargo-deny`, `.agents/checks/check_arch.py`, and workspace + doc tests.
  - `check-flutter`: non-generated Dart format, `dart analyze --fatal-infos --fatal-warnings`, and `flutter test`.
  - `check-all`: runs `check-rust` then `check-flutter`.
  - `codegen` / `check-codegen`: regenerate and verify `flutter_rust_bridge` and `build_runner` outputs after FFI, model, or provider changes.
- **1-hop project references:** `crates/server/AGENTS.md` (server & FoundationDB), `client/AGENTS.md` (Flutter & FRB FFI), `GLOSSARY.md` (domain symbols), `docs/adr/README.md` (ADR template & decisions), `REVIEW.md` (fresh cross-model review rubric).
