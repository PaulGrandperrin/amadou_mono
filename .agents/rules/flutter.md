---
trigger: glob
globs: "**/*.dart"
description: Reusable Flutter and Dart widget, lifecycle, async, and analyzer guardrails.
---

# Flutter & Dart Rules

- **Pure `build()`:** Never run business logic, async calls, or manual `Stream.listen()` inside `build()`. `[review]`
- **Lifecycle & async safety:** Always dispose controllers, timers, and subscriptions (or manage them via hooks). Never ignore futures, swallow exceptions, or use `BuildContext` across async gaps without checking `mounted`. `[lint: dart::use_build_context_synchronously]` `[lint: dart::cancel_subscriptions]` `[lint: dart::close_sinks]` `[lint: dart::unawaited_futures]` `[lint: dart::empty_catches]`
- **Types & suppression hygiene:** Never rely on `dynamic` calls, `print()`, or undocumented/unnecessary `// ignore:` comments. `[lint: dart::avoid_dynamic_calls]` `[lint: dart::avoid_print]` `[lint: dart::document_ignores]` `[lint: dart::unnecessary_ignore]`
- **Widgets & state:** Avoid `_build*()` widget helper methods and boolean flag soup; extract dedicated widget classes and model state with `sealed`/union types. `[review]`
