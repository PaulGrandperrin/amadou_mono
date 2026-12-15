# Client Rules (Amadou Flutter & FFI)

Generic Flutter/Dart rules live in `.agents/rules/flutter.md`; generic Rust rules live in `.agents/rules/rust.md`.

## Flutter Stack & Boundaries (`client/lib/`)
- **Thin UI boundary:** Keep domain logic, crypto, and validation in Rust (`crates/client_lib`), never in Dart. `[review]`
- **Declared stack:** Use `hooks_riverpod`, `flutter_hooks`, `go_router`, `drift`, and `package:logging`; never mix legacy `Navigator.push` or shared `setState` (Riverpod's `ref.listen` in `build()` is fine). `[review]`
- **High-risk UI boundaries:** Pause for plan review before modifying auth flows, secure token storage, FFI/RPC error mapping, web/platform support, or platform-adaptive Material/Cupertino UI. `[review]`

## FFI Bridge & Codegen (`client/rust/`)
- **Thin async bridge & thread merge:** Keep the `flutter_rust_bridge` wrapper thin, typed, and `async` by default, and initialize `RustLib.init()` only on the main Dart isolate. Because Flutter merges UI and platform threads onto the OS main thread, never use `#[frb(sync)]` except for microsecond non-blocking operations. Never let panics cross FFI (`client/rust/src/ffi/mod.rs` denies `unwrap_used`, `expect_used`, and `panic`), and bound client fan-out over blocking Rust work so FRB's worker pool cannot starve. `[lint: clippy::unwrap_used]` `[lint: clippy::expect_used]` `[review]`
- **Generated files:** Never hand-edit or commit gitignored codegen outputs (`client/rust/src/frb_generated.rs`, `client/lib/rust_ffi/**`, `*.g.dart`, `*.freezed.dart`) `[hook: pre-tool]`; regenerate via `codegen` and verify via `check-codegen` `[check: check-codegen]`. Keep generated Dart FFI types wrapped behind Riverpod providers/facades rather than leaking them across UI widgets. `[review]`
- **4-way version lockstep:** Keep `flutter_rust_bridge` versions identical across `client/rust/Cargo.toml` (`=x.y.z`), `client/pubspec.yaml`, the `flutter_rust_bridge_codegen` binary in `flake.nix`, and regenerated bindings. `[check: frb-lockstep]`
- **RPC workflow:** For cross-crate RPC changes, follow `.agents/skills/add-rpc-endpoint/SKILL.md`.
