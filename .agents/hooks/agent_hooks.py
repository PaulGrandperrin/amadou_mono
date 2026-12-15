#!/usr/bin/env python3
"""Google Antigravity lifecycle hooks.

Subcommands:
  pre-tool   Fail-closed safety gate (secrets, generated files, destructive shell commands)
  post-tool  Sub-5s formatting feedback loop (rustfmt / dart format via overwriteResult)
  stop       Bounded deterministic diff gate (anti-suppression, stale FRB codegen)
"""

from __future__ import annotations

import argparse
import fnmatch
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path


def repo_root() -> Path:
    return Path(__file__).resolve().parents[2]


def state_dir(root: Path) -> Path:
    d = root / ".agents" / ".state"
    d.mkdir(parents=True, exist_ok=True)
    return d


def read_payload() -> dict:
    raw = sys.stdin.read().strip()
    if not raw:
        return {}
    data = json.loads(raw)
    return data if isinstance(data, dict) else {}


def emit_json(obj: dict) -> None:
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def extract_tool_info(payload: dict) -> tuple[str, dict]:
    tc = payload.get("toolCall")
    if isinstance(tc, dict):
        name = str(tc.get("name") or "")
        args = tc.get("args") if isinstance(tc.get("args"), dict) else {}
        return name, args
    return "", {}


def extract_path(args: dict) -> str:
    for key in ("Path", "TargetFile", "path", "file_path"):
        val = args.get(key)
        if isinstance(val, str) and val:
            return val
    return ""


def extract_command(args: dict) -> str:
    for key in ("CommandLine", "command", "cmd"):
        val = args.get(key)
        if isinstance(val, str) and val:
            return val
    return ""


def normalize_rel(path_str: str, root: Path) -> str:
    if not path_str:
        return ""
    p = Path(path_str)
    try:
        if p.is_absolute():
            return p.resolve().relative_to(root.resolve()).as_posix()
        return (root / p).resolve().relative_to(root.resolve()).as_posix()
    except ValueError:
        return path_str.replace("\\", "/")


GENERATED_PATTERNS = (
    "client/rust/src/frb_generated.rs",
    "client/lib/rust_ffi/*",
    "*.g.dart",
    "*.freezed.dart",
)

SECRET_PATTERNS = (
    ".env",
    ".env.*",
    "*.pem",
    "*.key",
    "id_rsa",
    "id_rsa.*",
    "id_ed25519",
    "id_ed25519.*",
)

DESTRUCTIVE_SHELL_RULES: tuple[tuple[str, str], ...] = (
    (
        r"(^|[\s;&|])git\s+[^;&|]*\s--no-verify([\s;&|]|$)",
        "Refusing git command with --no-verify. Fix the hook failure instead of bypassing verification.",
    ),
    (
        r"(^|[\s;&|])git\s+reset(\s+[^;&|]*)?\s--hard([\s;&|]|$)",
        "Refusing destructive git reset --hard. Ask the user before discarding working tree or history changes.",
    ),
    (
        r"(^|[\s;&|])git\s+push(\s+[^;&|]*)?\s(--force([\s;&|]|$)|-f([\s;&|]|$))",
        "Refusing git push --force / -f. Ask the user before rewriting remote history.",
    ),
    (
        r"(^|[\s;&|])git\s+clean(\s+[^;&|]*)?\s-[a-zA-Z]*f",
        "Refusing destructive git clean -f. Ask the user before deleting untracked files.",
    ),
    (
        r"(^|[\s;&|])rm\s+[^;&|]*(-[a-zA-Z]*r[a-zA-Z]*f|-[a-zA-Z]*f[a-zA-Z]*r|--recursive[^;&|]*--force)\s+(/(\s|$)|~/?(\s|$)|\.(\s|$)|\.\.|\*|crates\b|client\b|\.git\b)",
        "Refusing destructive rm -rf targeting a high-impact path. Narrow the path or ask the user.",
    ),
)

WRITE_TOOLS = {
    "write_file",
    "edit_file",
    "write_to_file",
    "replace_file_content",
    "multi_replace_file_content",
}


def matches_any(rel: str, patterns: tuple[str, ...]) -> bool:
    if not rel:
        return False
    for pat in patterns:
        if fnmatch.fnmatch(rel, pat) or fnmatch.fnmatch(Path(rel).name, pat):
            return True
    return False


def cmd_pre_tool(root: Path) -> None:
    try:
        payload = read_payload()
        tool_name, args = extract_tool_info(payload)
        rel = normalize_rel(extract_path(args), root)
        cmd = extract_command(args)

        if rel and matches_any(rel, SECRET_PATTERNS):
            emit_json(
                {
                    "decision": "deny",
                    "reason": f"Refusing to access secret/credential file '{rel}'.",
                }
            )
            return

        if tool_name in WRITE_TOOLS and rel and matches_any(rel, GENERATED_PATTERNS):
            emit_json(
                {
                    "decision": "deny",
                    "reason": f"Refusing to edit generated file '{rel}'. Edit the source definition and run `codegen` in the root dev shell instead.",
                }
            )
            return

        if cmd:
            for pattern, reason in DESTRUCTIVE_SHELL_RULES:
                if re.search(pattern, cmd):
                    emit_json({"decision": "deny", "reason": reason})
                    return

        emit_json({})
    except Exception as exc:
        # Antigravity user/workspace PreToolUse hooks fail open on non-zero exit or crash.
        emit_json(
            {
                "decision": "deny",
                "reason": f"PreToolUse safety gate failed closed due to internal error: {exc}",
            }
        )


def cmd_post_tool(root: Path) -> None:
    try:
        payload = read_payload()
        _, args = extract_tool_info(payload)
        rel = normalize_rel(extract_path(args), root)
        if not rel or matches_any(rel, GENERATED_PATTERNS):
            emit_json({})
            return

        abs_path = root / rel
        if not abs_path.is_file():
            emit_json({})
            return

        notes: list[str] = []
        if rel.endswith(".rs") and shutil.which("rustfmt"):
            res = subprocess.run(
                ["rustfmt", "--edition", "2021", "--check", str(abs_path)],
                cwd=root,
                capture_output=True,
                text=True,
                timeout=4,
                check=False,
            )
            if res.returncode != 0:
                notes.append(
                    f"[format-check] `rustfmt --check {rel}` reported formatting or syntax issues; run `cargo fmt --all`."
                )
        elif rel.endswith(".dart") and shutil.which("dart"):
            res = subprocess.run(
                ["dart", "format", "--output=none", "--set-exit-if-changed", str(abs_path)],
                cwd=root / "client",
                capture_output=True,
                text=True,
                timeout=4,
                check=False,
            )
            if res.returncode != 0 and "An unexpected error was encountered by the Dart CLI" not in res.stderr:
                notes.append(f"[format-check] `dart format` differs on `{rel}`; format before finishing.")

        if notes:
            original = payload.get("result")
            notice = "\n".join(notes)
            combined = f"{original}\n\n{notice}" if isinstance(original, str) and original else notice
            emit_json({"overwriteResult": combined})
        else:
            emit_json({})
    except Exception:
        emit_json({})


def scan_added_diff(root: Path) -> list[str]:
    findings: list[str] = []
    res = subprocess.run(
        ["git", "diff", "HEAD", "--unified=0", "--", "crates/", "client/rust/", "client/lib/"],
        cwd=root,
        capture_output=True,
        text=True,
        timeout=5,
        check=False,
    )
    if res.returncode != 0 or not res.stdout.strip():
        return findings

    cur_file = ""
    ffi_sources_touched: list[Path] = []
    for line in res.stdout.splitlines():
        if line.startswith("+++ b/"):
            cur_file = line[6:]
            if cur_file.startswith("client/rust/src/ffi/") or cur_file == "client/rust/src/mirrors.rs":
                p = root / cur_file
                if p.is_file():
                    ffi_sources_touched.append(p)
            continue
        if not line.startswith("+") or line.startswith("+++"):
            continue
        added = line[1:]
        if matches_any(cur_file, GENERATED_PATTERNS):
            continue
        if cur_file.endswith(".rs"):
            if re.search(r"^\s*#!?\[allow\(", added):
                findings.append(
                    f"{cur_file}: added `#[allow(...)]` (use `#[expect(..., reason = \"...\")]` or fix the root cause)"
                )
            if re.search(r"\b(dbg!|todo!)\s*\(", added):
                findings.append(f"{cur_file}: added `dbg!()` or `todo!()` macro")
        elif cur_file.endswith(".dart"):
            if re.search(r"//\s*ignore(_for_file)?:", added):
                findings.append(
                    f"{cur_file}: added Dart `// ignore:` suppression (verify justification and `document_ignores`)"
                )

    if ffi_sources_touched:
        gen_rs = root / "client/rust/src/frb_generated.rs"
        if not gen_rs.is_file():
            findings.append(
                "FFI sources changed and client/rust/src/frb_generated.rs is missing; run `codegen` in the root dev shell."
            )
        else:
            newest_src = max(p.stat().st_mtime for p in ffi_sources_touched)
            if gen_rs.stat().st_mtime + 0.5 < newest_src:
                findings.append(
                    "FFI sources are newer than client/rust/src/frb_generated.rs; run `codegen` in the root dev shell."
                )
    return findings


def cmd_stop(root: Path) -> None:
    try:
        payload = read_payload()
        if payload.get("stopHookActive") is True or payload.get("stop_hook_active") is True:
            emit_json({})
            return

        counter_file = state_dir(root) / "stop-hook-count"
        findings = scan_added_diff(root)
        if not findings:
            counter_file.unlink(missing_ok=True)
            emit_json({})
            return

        count = 0
        if counter_file.exists():
            try:
                count = int(counter_file.read_text().strip() or "0")
            except ValueError:
                count = 0
        if count >= 2:
            counter_file.unlink(missing_ok=True)
            emit_json({})
            return

        counter_file.write_text(str(count + 1))
        summary = "Stop gate detected potential rule violations in uncommitted diff:\n- " + "\n- ".join(findings[:8])
        emit_json({"decision": "continue", "reason": summary})
    except Exception:
        emit_json({})


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=("pre-tool", "post-tool", "stop"))
    args = parser.parse_args()
    root = repo_root()

    if args.command == "pre-tool":
        cmd_pre_tool(root)
    elif args.command == "post-tool":
        cmd_post_tool(root)
    elif args.command == "stop":
        cmd_stop(root)


if __name__ == "__main__":
    main()
