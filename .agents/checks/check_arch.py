#!/usr/bin/env python3
"""Fast deterministic architectural & Antigravity harness fitness checks.

Run via `check-rust` in the root flake.nix dev shell. Every failure message
names the exact file, violated invariant, and remediation step.
"""

from __future__ import annotations

import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

KNOWN_CHECKS = {"workspace-lints", "crate-layers", "frb-lockstep", "check-codegen"}
KNOWN_HOOKS = {"pre-tool", "post-tool", "stop"}
ANTIGRAVITY_TOOL_EVENTS = {"PreToolUse", "PostToolUse"}
ANTIGRAVITY_FLAT_EVENTS = {"SessionStart", "PreInvocation", "PostInvocation", "Stop"}
ANTIGRAVITY_EVENTS = ANTIGRAVITY_TOOL_EVENTS | ANTIGRAVITY_FLAT_EVENTS

RULE_DOCS = (
    ".agents/rules/project.md",
    ".agents/rules/rust.md",
    ".agents/rules/flutter.md",
    ".agents/rules/dependencies.md",
    "crates/server/AGENTS.md",
    "client/AGENTS.md",
)

ALL_HARNESS_DOCS = (
    "AGENTS.md",
    "REVIEW.md",
    "GLOSSARY.md",
    *RULE_DOCS,
)

GENERATED_OR_PLACEHOLDER_PREFIXES = (
    "client/rust/src/frb_generated.rs",
    "client/lib/rust_ffi",
)


def parse_dart_enabled_lints() -> set[str]:
    text = (ROOT / "client/analysis_options.yaml").read_text()
    lints: set[str] = set()
    in_errors = False
    in_rules = False
    for raw in text.splitlines():
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if raw.startswith("  errors:"):
            in_errors, in_rules = True, False
            continue
        if raw.startswith("  rules:"):
            in_errors, in_rules = False, True
            continue
        if not raw.startswith("    "):
            in_errors = in_rules = False
            continue
        if in_errors:
            m = re.match(r"^([a-z0-9_]+)\s*:\s*(error|warning|info)\b", stripped)
            if m:
                lints.add(m.group(1))
        elif in_rules:
            m = re.match(r"^-\s+([a-z0-9_]+)\b", stripped)
            if m:
                lints.add(m.group(1))
    return lints


def check_workspace_lints(errors: list[str]) -> None:
    root_toml = tomllib.loads((ROOT / "Cargo.toml").read_text())
    members = root_toml.get("workspace", {}).get("members", [])
    for member in members:
        manifest = ROOT / member / "Cargo.toml"
        data = tomllib.loads(manifest.read_text())
        if data.get("lints", {}).get("workspace") is not True:
            errors.append(
                f"{manifest.relative_to(ROOT)}: missing `[lints] workspace = true` (required for workspace lint inheritance)."
            )


def check_crate_layers(errors: list[str]) -> None:
    rules = {
        "crates/common/Cargo.toml": {"amadou_server", "amadou_client_lib", "tokio", "foundationdb", "poem"},
        "client/rust/Cargo.toml": {"amadou_server", "foundationdb", "poem"},
    }
    for rel, forbidden in rules.items():
        data = tomllib.loads((ROOT / rel).read_text())
        deps = set(data.get("dependencies", {}).keys())
        for target_cfg in data.get("target", {}).values():
            if isinstance(target_cfg, dict):
                deps.update(target_cfg.get("dependencies", {}).keys())
        bad = sorted(deps & forbidden)
        if bad:
            errors.append(
                f"{rel}: violates layer boundary by depending on {', '.join(bad)} (see .agents/rules/project.md)."
            )


def check_frb_lockstep(errors: list[str]) -> None:
    cargo = tomllib.loads((ROOT / "client/rust/Cargo.toml").read_text())
    cargo_frb = cargo.get("dependencies", {}).get("flutter_rust_bridge")
    cargo_ver = str(cargo_frb.get("version", "")) if isinstance(cargo_frb, dict) else str(cargo_frb or "")
    cargo_clean = cargo_ver.lstrip("=^~ ")

    pubspec_text = (ROOT / "client/pubspec.yaml").read_text()
    m = re.search(r"^\s*flutter_rust_bridge:\s*['\"]?([^'\"\s#]+)", pubspec_text, re.MULTILINE)
    pub_ver = m.group(1).lstrip("=^~ ") if m else ""

    if not cargo_ver.startswith("="):
        errors.append(
            f"client/rust/Cargo.toml: flutter_rust_bridge must be exact-pinned as `=x.y.z`, got `{cargo_ver}` (see client/AGENTS.md)."
        )
    if cargo_clean != pub_ver:
        errors.append(
            f"FRB version drift: client/rust/Cargo.toml has `{cargo_ver}` while client/pubspec.yaml has `{pub_ver}` (keep in lockstep and re-run `codegen`)."
        )

    if shutil.which("flutter_rust_bridge_codegen"):
        res = subprocess.run(
            ["flutter_rust_bridge_codegen", "--version"],
            capture_output=True,
            text=True,
            timeout=5,
            check=False,
        )
        m_cli = re.search(r"(\d+\.\d+\.\d+)", res.stdout or res.stderr)
        if m_cli and m_cli.group(1) != cargo_clean:
            errors.append(
                f"FRB CLI drift: `flutter_rust_bridge_codegen` is `{m_cli.group(1)}` while client/rust/Cargo.toml has `{cargo_ver}`."
            )


def check_enforcement_tags(errors: list[str]) -> None:
    root_toml = tomllib.loads((ROOT / "Cargo.toml").read_text())
    ws_lints = root_toml.get("workspace", {}).get("lints", {})
    rust_lints = set(ws_lints.get("rust", {}).keys())
    rustdoc_lints = set(ws_lints.get("rustdoc", {}).keys())
    clippy_lints = set(ws_lints.get("clippy", {}).keys())
    dart_lints = parse_dart_enabled_lints()

    tag_re = re.compile(r"`\[(lint|check|hook):\s*([^\]]+)\]`")
    for rel in RULE_DOCS:
        p = ROOT / rel
        if not p.is_file():
            errors.append(f"{rel}: expected rule file does not exist.")
            continue
        text = p.read_text()
        for kind, raw_target in tag_re.findall(text):
            target = raw_target.strip()
            if kind == "lint":
                if target.startswith("rust::"):
                    name = target.removeprefix("rust::")
                    if name not in rust_lints:
                        errors.append(f"{rel}: `[lint: {target}]` is not enabled in Cargo.toml [workspace.lints.rust].")
                elif target.startswith("rustdoc::"):
                    name = target.removeprefix("rustdoc::")
                    if name not in rustdoc_lints:
                        errors.append(f"{rel}: `[lint: {target}]` is not enabled in Cargo.toml [workspace.lints.rustdoc].")
                elif target.startswith("clippy::"):
                    name = target.removeprefix("clippy::")
                    if name not in clippy_lints:
                        errors.append(f"{rel}: `[lint: {target}]` is not enabled in Cargo.toml [workspace.lints.clippy].")
                elif target.startswith("dart::"):
                    name = target.removeprefix("dart::")
                    if name not in dart_lints:
                        errors.append(f"{rel}: `[lint: {target}]` is not enabled in client/analysis_options.yaml.")
                else:
                    errors.append(f"{rel}: unknown lint namespace in `[lint: {target}]`.")
            elif kind == "check" and target not in KNOWN_CHECKS:
                errors.append(f"{rel}: unknown check id in `[check: {target}]`.")
            elif kind == "hook" and target not in KNOWN_HOOKS:
                errors.append(f"{rel}: unknown hook subcommand in `[hook: {target}]`.")


def check_markdown_paths(errors: list[str]) -> None:
    docs = [ROOT / rel for rel in ALL_HARNESS_DOCS if (ROOT / rel).is_file()]
    skills_dir = ROOT / ".agents" / "skills"
    if skills_dir.is_dir():
        docs.extend(sorted(skills_dir.glob("*/SKILL.md")))

    path_re = re.compile(
        r"`((?:\.agents|crates|client|docs)/[A-Za-z0-9_./-]+|(?:AGENTS|REVIEW|GLOSSARY)\.md|Cargo\.toml|flake\.nix|deny\.toml)`"
    )
    for doc in docs:
        rel_doc = doc.relative_to(ROOT)
        text = doc.read_text()
        for candidate in path_re.findall(text):
            if "*" in candidate or "NNNN" in candidate:
                continue
            if candidate.startswith(GENERATED_OR_PLACEHOLDER_PREFIXES):
                continue
            if not (ROOT / candidate).exists():
                errors.append(f"{rel_doc}: referenced path `{candidate}` does not exist.")


def check_skills(errors: list[str]) -> None:
    skills_dir = ROOT / ".agents" / "skills"
    if not skills_dir.is_dir():
        return
    for skill_dir in sorted(p for p in skills_dir.iterdir() if p.is_dir()):
        skill_md = skill_dir / "SKILL.md"
        if not skill_md.is_file():
            errors.append(f".agents/skills/{skill_dir.name}: missing SKILL.md.")
            continue
        text = skill_md.read_text()
        lines = text.splitlines()
        if len(lines) > 500:
            errors.append(f"{skill_md.relative_to(ROOT)}: exceeds 500-line skill cap ({len(lines)} lines).")
        if not text.startswith("---\n"):
            errors.append(f"{skill_md.relative_to(ROOT)}: missing YAML frontmatter.")
            continue
        parts = text.split("---\n", 2)
        if len(parts) < 3:
            errors.append(f"{skill_md.relative_to(ROOT)}: unclosed YAML frontmatter.")
            continue
        fm, body = parts[1], parts[2]
        m_name = re.search(r"(?m)^name:\s*(\S+)\s*$", fm)
        if not m_name or m_name.group(1) != skill_dir.name:
            errors.append(f"{skill_md.relative_to(ROOT)}: frontmatter `name` must match directory `{skill_dir.name}`.")
        if not re.search(r"(?m)^description:\s*\S+", fm):
            errors.append(f"{skill_md.relative_to(ROOT)}: missing non-empty frontmatter `description`.")
        if re.search(r"\btry again\b", body, re.IGNORECASE):
            errors.append(f"{skill_md.relative_to(ROOT)}: contains banned 'try again' loop wording.")
        if re.search(r"curl\b[^|\n]*\|\s*(?:ba)?sh\b", body):
            errors.append(f"{skill_md.relative_to(ROOT)}: contains unsafe `curl | sh` pattern.")


def check_antigravity_config(errors: list[str]) -> None:
    # 1. Validate .agents/hooks.json Antigravity named-hook schema and flat Stop entries
    hooks_path = ROOT / ".agents" / "hooks.json"
    if not hooks_path.is_file():
        errors.append(".agents/hooks.json: missing Antigravity hook config.")
    else:
        try:
            hooks_cfg = json.loads(hooks_path.read_text())
        except json.JSONDecodeError as exc:
            errors.append(f".agents/hooks.json: invalid JSON ({exc}).")
            hooks_cfg = None

        if isinstance(hooks_cfg, dict):
            for hook_name, cfg in hooks_cfg.items():
                if hook_name in ANTIGRAVITY_EVENTS:
                    errors.append(
                        f".agents/hooks.json: top-level key `{hook_name}` must be nested under a named hook key per Antigravity schema."
                    )
                    continue
                if not isinstance(cfg, dict):
                    errors.append(f".agents/hooks.json: hook `{hook_name}` must map to an object.")
                    continue
                for event, entries in cfg.items():
                    if event == "enabled":
                        continue
                    if event not in ANTIGRAVITY_EVENTS:
                        errors.append(f".agents/hooks.json: unknown event `{event}` under `{hook_name}`.")
                        continue
                    if not isinstance(entries, list):
                        errors.append(f".agents/hooks.json: `{hook_name}.{event}` must be a list.")
                        continue
                    if event in ANTIGRAVITY_FLAT_EVENTS:
                        for entry in entries:
                            if not isinstance(entry, dict) or "hooks" in entry or "matcher" in entry:
                                errors.append(
                                    f".agents/hooks.json: `{hook_name}.{event}` must be a flat array of command objects (nested matcher/hooks is silently dropped by Antigravity)."
                                )
                            else:
                                _check_hook_command(hook_name, event, entry, errors)
                    else:
                        for entry in entries:
                            if not isinstance(entry, dict) or not isinstance(entry.get("hooks"), list):
                                errors.append(f".agents/hooks.json: `{hook_name}.{event}` entries must contain a `hooks` array.")
                                continue
                            for handler in entry["hooks"]:
                                if isinstance(handler, dict):
                                    _check_hook_command(hook_name, event, handler, errors)

    # 2. Enforce Antigravity 1-level scan, snake_case trigger frontmatter, and @[label](path) resolution
    agents_rules = ROOT / ".agents" / "rules"
    if agents_rules.is_dir():
        for entry in sorted(agents_rules.iterdir()):
            if entry.is_dir():
                errors.append(
                    f".agents/rules/{entry.name}: subdirectories are ignored by Antigravity without .agents/rules.json; keep .agents/rules/ flat."
                )
        for rule_file in sorted(agents_rules.glob("*.md")):
            text = rule_file.read_text()
            if re.search(r"(?m)^trigger:\s*(alwaysOn|modelDecision)\b", text):
                errors.append(
                    f"{rule_file.relative_to(ROOT)}: invalid camelCase trigger (use snake_case `always_on` / `glob` / `model_decision`)."
                )
            if not re.search(r"(?m)^trigger:\s*(always_on|glob|model_decision)\b", text):
                errors.append(f"{rule_file.relative_to(ROOT)}: missing valid `trigger:` frontmatter.")
            for _, rel_ref in re.findall(r"@\[([^\]]+)\]\(([^)]+)\)", text):
                if not (rule_file.parent / rel_ref).resolve().is_file():
                    errors.append(f"{rule_file.relative_to(ROOT)}: broken `@[...]({rel_ref})` redirect target.")


def _check_hook_command(hook_name: str, event: str, handler: dict, errors: list[str]) -> None:
    cmd = handler.get("command")
    if not isinstance(cmd, str) or not cmd.strip():
        errors.append(f".agents/hooks.json: `{hook_name}.{event}` handler missing `command`.")
        return
    exe = shlex.split(cmd)[0]
    if exe.startswith("./"):
        target = (ROOT / ".agents" / exe[2:]).resolve()
        if not target.is_file():
            errors.append(f".agents/hooks.json: `{hook_name}.{event}` command target `{exe}` does not exist.")
        elif not os.access(target, os.X_OK):
            errors.append(f".agents/hooks.json: `{hook_name}.{event}` command target `{exe}` is not executable.")


def main() -> int:
    errors: list[str] = []
    check_workspace_lints(errors)
    check_crate_layers(errors)
    check_frb_lockstep(errors)
    check_enforcement_tags(errors)
    check_markdown_paths(errors)
    check_skills(errors)
    check_antigravity_config(errors)

    if errors:
        sys.stderr.write("Architectural & harness fitness check failed:\n")
        for err in errors:
            sys.stderr.write(f"  - {err}\n")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
