# Client Rules (Flutter, Dart & FFI)

## Flutter & Dart (`client/lib/`)
- **Thin UI boundary:** Keep domain logic, crypto, and validation in Rust (`amadou_client_lib`), never in Dart.
- **Pure `build()`:** Never run business logic, async calls, or manual `Stream.listen()` in `build()` (Riverpod's `ref.listen` is fine).
- **Declared stack:** Use `hooks_riverpod`, `flutter_hooks`, `go_router`, `drift`, and `package:logging`; never mix legacy `Navigator.push` or shared `setState`.
- **Widgets, state & lifecycles:** Avoid `_build*()` widget helpers and boolean flag soup; extract `StatelessWidget` / `HookConsumerWidget` classes and use `sealed`/union state. Manage controllers and timers via `flutter_hooks` (`use*Controller`) or dispose them explicitly.

## FFI Bridge & Codegen (`client/rust/`)
- **Thin async bridge:** Keep the `flutter_rust_bridge` wrapper thin, typed, and `async` by default; never let panics cross FFI or block the UI thread with heavy `#[frb(sync)]` calls.
- **Generated files:** Never hand-edit or commit gitignored codegen outputs (`rust/src/frb_generated.rs`, `lib/rust_ffi/**`, `*.g.dart`, `*.freezed.dart`); regenerate via `codegen` in the root dev shell.
- **Version lockstep:** Keep `flutter_rust_bridge` versions synchronized across `client/rust/Cargo.toml` (`=x.y.z`), `client/pubspec.yaml`, and the `flutter_rust_bridge_codegen` CLI.
