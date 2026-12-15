---
trigger: glob
globs: "**/Cargo.toml,**/pubspec.yaml,flake.nix"
description: Reusable changelog-driven dependency update, pinning, and policy rules.
---

# Dependency Update Rules

- **Changelog-driven updates:** When updating any direct dependency (`Cargo.toml`, `pubspec.yaml`, `flake.nix`), read its changelog or release notes across all traversed versions (fallback: upstream `git log`; never guess from memory, and report explicitly if unreachable). `[review]`
- **Proactive migration & cleanup:** Apply recommended migrations, deprecation fixes, and removal of obsolete workarounds or pins discovered in the changelog. Propose larger or behavioral changes before editing, and commit non-trivial code adoptions separately from the dependency/lockfile bump. `[review]`
- **Pin & workaround annotations:** Annotate every pinned or held-back dependency with the exact reason, removal condition, and upstream issue or changelog URL. `[review]`
- **Policy & lockstep checks:** Verify dependency policy (`cargo deny check bans licenses sources`, plus `advisories` when online) and keep coupled cross-language bridge versions synchronized. `[review]`
