# Client Rules (Flutter, Dart & FFI)

## Flutter & Dart (`client/lib/`)
- Keep UI thin; domain logic, crypto, and validation belong in Rust (`amadou_client_lib`).
- No business logic, async calls, or manual `Stream.listen()` subscriptions in `build()` (Riverpod's `ref.listen` is fine).
- Prefer dedicated `StatelessWidget` / `HookConsumerWidget` classes over `_build*()` helper methods, and `sealed`/union state over boolean flag soup.
- Use `flutter_hooks` (`use*Controller`) or explicitly dispose every controller, timer, and subscription; always check `context.mounted` before using `BuildContext` after an `await`.
- Use the declared stack (`hooks_riverpod`, `flutter_hooks`, `go_router`, `drift`, `package:logging`); never use `print` outside tests or mix legacy `Navigator.push` / shared `setState`.

## FFI Bridge & Codegen (`client/rust/`)
- Keep the `flutter_rust_bridge` wrapper thin, typed, and `async` by default. Never panic across FFI (no `.unwrap()` / `.expect()` / `panic!`) and never block the UI thread with heavy `#[frb(sync)]` calls.
- Generated files (`rust/src/frb_generated.rs`, `lib/rust_ffi/**`, `*.g.dart`, `*.freezed.dart`) are gitignored and recreated by `codegen` in the root dev shell; never commit or hand-edit them.
- Keep `flutter_rust_bridge` versions in lockstep across `client/rust/Cargo.toml` (`=x.y.z`), `client/pubspec.yaml`, and the `flutter_rust_bridge_codegen` CLI whenever upgrading.
