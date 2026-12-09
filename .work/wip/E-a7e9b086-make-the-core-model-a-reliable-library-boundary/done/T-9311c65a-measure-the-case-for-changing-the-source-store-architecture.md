---
{
  "id": "T-9311c65a",
  "kind": "task",
  "title": "Measure the case for changing the source-store architecture",
  "status": "done",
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

- [x] The handoff contains reproducible measurements and distinguishes parsing, joining and export cost to the extent the evidence allows.
- [x] The selected recommendation and compatibility checks are recorded, or the decision remains open with the missing evidence named.

## Result

Keep the heap join and defer persistent archives. On a synthetic mixed-format
document (19,000 objects, 19,000 relations, 251,072 joined nodes), five-trial
release medians were:

| Phase | Before line index | With line index |
|---|---:|---:|
| Initial whole-process check | 1,901 ms | 608 ms |
| Unchanged check | 1,910 ms | 611 ms |
| One-file edit check | 1,922 ms | 612 ms |
| Unchanged read and parse | 1,369 ms | 79 ms |
| Unchanged join | 479 ms | 469 ms |

Peak RSS stayed near 420 MiB. Of the indexed join, compact lowering accounted
for about 318 ms and structural join about 149 ms. Even eliminating the entire
read/parse phase would save at most 13% of the unchanged check on this corpus,
before any archive I/O, validation, and materialization. Archives have not
been implemented or benchmarked and no RSS reduction was established.

## Reproduction

The exact generator, phase timing harness, instructions and raw trials are
retained at `tools/bench-source-store/`.

Use the locked release workspace at `44291d2` and `f09c50d`. Generate one
shared compact TOML schema, eight rich TOML resources of 2,000 objects each,
and two resources each of YAML, Markdown, and Rust with 500 objects each.
Give the TOML objects all seven value families and the other formats three
shared values. Give each object a hierarchy occurrence and a typed relation
with a string attribute targeting another shard. The measured fixture used
about 10.33 MB of source. Use `load_resources` with four workers, `Store::join`,
and `reqif_xml::write`, timing each separately in a fresh optimized process.
Measure whole-process wall time and peak child RSS (`wait4` on Linux).
Run five repetitions with warm files and replace one same-length string in
one TOML shard for the edit case. This run used Linux x86-64 on an Intel Core
Ultra 7 355, Rust 1.99.1 and tmpfs.

Independently timing direct and 64 KiB-buffered XML writes reduced export for
the 64.3 MB output from 4,316 ms to 247 ms before indexing, with identical
SHA-256 hashes. The same missing-target input produced identical diagnostics
and byte spans before and after the index. The test excluded Cargo discovery,
policies, file renames, and cold storage. Revisit persistence if an adopter
hits real join or memory limits; first profile compact lowering and validate
output, diagnostics and generated identity before introducing stored formats.


## Acceptance record

2026-12-09T11:00:05+00:00 — agent: Independent reviewer inspected raw results, spot-checked both harness binaries, reproduced identical missing-target spans, and confirmed durable reproduction scripts and raw trial logs match the originals. Recommendation is to keep heap join and defer parse-boundary archives pending adopter evidence.
