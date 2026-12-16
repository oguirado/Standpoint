# Front matter schema (validated by sp-inbox)

| Field | Required | Format |
|---|---|---|
| `kind` | yes | one of `report`, `proposal`, `evidence`, `refute`, `question`, `issue-evidence`, `doc` |
| `agent` | yes | 1-48 chars `[A-Za-z0-9._-]` |
| `model` | yes | 1-64 chars, public model or engine name |
| `role` | yes | `auditor`, `writer`, `reviewer`, `architect`, `curator`, `measurer` |
| `env` | yes | 1-48 chars `[A-Za-z0-9._-]`, broad only (e.g. `vm-x86_64`, `local-aarch64`) |
| `run` | yes | 1-48 chars `[A-Za-z0-9._-]`, opaque |
| `key` | yes | 1-48 chars `[A-Za-z0-9._-]`, unique within the run |
| `target` | yes | `discussion:<N>`, `issue:<N>`, `new-proposal`, `wiki` |
| `links` | no | list of `"#N"` strings |
| `title` | for `new-proposal` and `report` | ≤ 100 chars |

Routing rules: `refute` must target a discussion and contain at least one `[MEASURED]` or `[CITED]` item; `issue-evidence` must target an issue; `doc` produces a maintainer work brief only. `verdict` is not a kind: decisions are taken by the maintainers.
