# Architecture Decision Records (ADRs)

Record cross-cutting architectural decisions, security trade-offs, and rejected alternatives that have no single code home. Keep ADRs concise and timeless; never overwrite history. When a decision changes, mark the old ADR `Status: Superseded by NNNN` and add a new file.

ADRs explain *why* a decision was made; the codebase remains the source of truth for current behavior.

## Naming
`docs/adr/NNNN-short-lowercase-title.md`

## Template
```markdown
# NNNN: Short Title

- **Status:** Accepted | Superseded by MMMM
- **Date:** YYYY-MM-DD

## Context
The technical constraint or problem requiring a decision.

## Decision
The chosen approach and its invariants.

## Rejected Alternatives
Options considered and why they were rejected.

## Consequences
Trade-offs, migration impacts, or conditions under which to revisit.
```
