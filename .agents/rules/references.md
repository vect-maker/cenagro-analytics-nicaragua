---
trigger: always_on
---

# Workspace Reference Rules

## Using `references/`
* Repositories under `references/` are **read-only examples** from other projects.
* Consult them for **idiomatic patterns** and architecture examples, **never** for unrelated business logic.
* **Never** modify files inside `references/` or import/link code from `references/` into project source directories.
* If `references/` is empty, it can be populated on demand via `just references clone`.
