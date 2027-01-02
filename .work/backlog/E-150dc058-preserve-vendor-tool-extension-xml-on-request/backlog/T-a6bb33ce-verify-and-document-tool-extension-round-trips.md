---
{
  "id": "T-a6bb33ce",
  "kind": "task",
  "title": "Verify and document tool-extension round trips",
  "status": "backlog",
  "parent": "E-150dc058",
  "depends_on": [
    "S-12c8d5c6"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Verify and document tool-extension round trips

Provide an end-to-end fixture and usage documentation so exchange users can verify what opting in preserves and where that data is available.

## Scope

Use the namespace cases from T-36d2e580 in a CLI round-trip fixture with ordinary requirements data. Test failures against an existing output file, and confirm the SQLite index and Lua snapshots don't include raw vendor payloads. Update the CLI reference and the supported-profile page with the actual option, defaults, limits, and preservation guarantee.

## Acceptance criteria

- [ ] The round-trip fixture covers multiple extension blocks and a prefix inherited from the ReqIF root, and demonstrates that ordinary core validation still runs.
- [ ] The failure fixture confirms an existing output remains intact, and the index and Lua checks demonstrate that vendor payload bodies are absent.
- [ ] The CLI and profile docs give a reproducible round-trip command and specify what the tool preserves and what it leaves to the vendor tool.
