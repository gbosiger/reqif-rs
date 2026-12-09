---
{
  "id": "T-9311c65a",
  "kind": "task",
  "title": "Measure the case for changing the source-store architecture",
  "status": "wip",
  "parent": "E-a7e9b086",
  "depends_on": [
    "T-51e46be0"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Measure the case for changing the source-store architecture

Determine whether incremental reuse or a different join boundary would solve an observed adopter problem.

## Scope

Map the incremental plan to existing `ResourceStore` and compact lowering. Measure elapsed time and peak memory for repeat checks and one-file edits on a representative corpus; record input size, environment and command. Compare keeping the current model, a smaller refactor and an incremental boundary. Archive/mmap implementation is outside this investigation.

Preliminary Linux x86-64 baseline at `a700f81`, with the release CLI and four
workers: one TOML file declared a type, ten files supplied 5,000 bare objects
each (2,200,310 input bytes; 100,005 joined nodes). Three `check --input …`
runs took 1.974 s initially, 1.948 s unchanged, and 2.044 s after editing one file,
with peak RSS of roughly 200 MiB. `export --input … --output …` took 3.848 s.
Wall time and per-child peak RSS came from `perf_counter` and `wait4` on the same
machine. This synthetic case does not isolate parser vs join costs or represent
XHTML, attribute-heavy, or mixed-format workloads.

## Acceptance criteria

- [ ] The handoff contains reproducible measurements and distinguishes parsing, joining and export cost to the extent the evidence allows.
- [ ] The selected recommendation and compatibility checks are recorded, or the decision remains open with the missing evidence named.
