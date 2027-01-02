---
{
  "id": "S-12c8d5c6",
  "kind": "story",
  "title": "Preserve tool extensions through XML and cargo req",
  "status": "backlog",
  "parent": "E-150dc058",
  "depends_on": [
    "T-2e69f5e2"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Preserve tool extensions through XML and cargo req

A user receiving a vendor ReqIF document can explicitly authorize `cargo req` to preserve its tool extensions during exchange.

## Behavior

Handle root-level `TOOL-EXTENSIONS` and each `REQ-IF-TOOL-EXTENSION` in `reqif-xml`. Extract the namespace-complete fragment before emitting the existing payload event. Run export preflight before writing any payload bytes and emit the extension blocks in document order. Thread the proposed `--tool-extensions preserve` option through XML loading, core join, and XML writing. Add matching library options while preserving the strict behavior of existing entry points. Keep the existing CLI staging and publication path.

## Acceptance criteria

- [ ] With the option enabled, a vendor document passes `check` and can be exported and read back with its extension contents and order preserved according to T-36d2e580.
- [ ] Loading without the option reports the extension and names the opt-in; attempting to export an extension-bearing store without opting in fails before writing bytes and never drops the payload silently.

Verification: exercise explicit input and workspace discovery, as well as export to stdout and to a file.
