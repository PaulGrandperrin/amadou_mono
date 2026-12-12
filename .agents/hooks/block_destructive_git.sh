#!/usr/bin/env sh
set -eu

payload="$(cat)"

extract_command() {
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$payload" | jq -r '.toolCall.args | (.CommandLine // .command // .cmd // "")' 2>/dev/null || true
  elif command -v python3 >/dev/null 2>&1; then
    printf '%s' "$payload" | python3 -c '
import json, sys
try:
    args = json.load(sys.stdin).get("toolCall", {}).get("args", {})
    if isinstance(args, dict):
        for key in ("CommandLine", "command", "cmd"):
            val = args.get(key)
            if isinstance(val, str):
                print(val)
                break
except Exception:
    pass
' 2>/dev/null || true
  else
    printf '%s' "$payload" | sed -nE 's/.*"args"[^{]*\{[^}]*"(CommandLine|command|cmd)"[[:space:]]*:[[:space:]]*"([^"]+)".*/\2/p' | head -n 1 || true
  fi
}

cmd="$(extract_command)"

deny() {
  printf '{"decision":"deny","reason":"%s"}\n' "$1"
  exit 0
}

if printf '%s\n' "$cmd" | grep -Eq '(^|[[:space:];&|])git[[:space:]][^;&|]*[[:space:]]--no-verify([[:space:];&|]|$)'; then
  deny "Refusing git command with --no-verify. Fix the hook failure instead of bypassing verification."
fi

if printf '%s\n' "$cmd" | grep -Eq '(^|[[:space:];&|])git[[:space:]]+reset([[:space:]][^;&|]*)?[[:space:]]--hard([[:space:];&|]|$)'; then
  deny "Refusing destructive git reset --hard. Ask the user before discarding working tree or history changes."
fi

if printf '%s\n' "$cmd" | grep -Eq '(^|[[:space:];&|])git[[:space:]]+push([[:space:]][^;&|]*)?[[:space:]](--force([[:space:];&|]|$)|-f([[:space:];&|]|$))'; then
  deny "Refusing git push --force / -f. Ask the user before rewriting remote history."
fi

if printf '%s\n' "$cmd" | grep -Eq '(^|[[:space:];&|])git[[:space:]]+clean([[:space:]][^;&|]*)?[[:space:]]-[a-zA-Z]*f'; then
  deny "Refusing destructive git clean -f. Ask the user before deleting untracked files."
fi

printf '{}\n'
