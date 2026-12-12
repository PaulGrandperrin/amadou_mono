#!/usr/bin/env sh
set -eu

payload="$(cat)"

extract_path() {
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$payload" | jq -r '.toolCall.args | (.Path // .TargetFile // .path // .file_path // "")' 2>/dev/null || true
  elif command -v python3 >/dev/null 2>&1; then
    printf '%s' "$payload" | python3 -c '
import json, sys
try:
    args = json.load(sys.stdin).get("toolCall", {}).get("args", {})
    if isinstance(args, dict):
        for key in ("Path", "TargetFile", "path", "file_path"):
            val = args.get(key)
            if isinstance(val, str):
                print(val)
                break
except Exception:
    pass
' 2>/dev/null || true
  else
    printf '%s' "$payload" | sed -nE 's/.*"args"[^{]*\{[^}]*"(Path|TargetFile|path|file_path)"[[:space:]]*:[[:space:]]*"([^"]+)".*/\2/p' | head -n 1 || true
  fi
}

target_path="$(extract_path)"

case "$target_path" in
  */client/rust/src/frb_generated.rs|client/rust/src/frb_generated.rs|*/client/lib/rust_ffi/*|client/lib/rust_ffi/*|*.g.dart|*.freezed.dart)
    printf '{"decision":"deny","reason":"Refusing to edit generated file. Edit the source definition and run `codegen` in the root dev shell instead."}\n'
    ;;
  *)
    printf '{}\n'
    ;;
esac
