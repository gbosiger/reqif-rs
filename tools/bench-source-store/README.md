# Source-store benchmark (T-9311c65a)

`build.py` builds the locked release CLI
to obtain the exact loader/core/XML release artifacts and links `bench.rs` against
them with `rustc -C opt-level=3`.

```sh
repo="$(git rev-parse --show-toplevel)"
scratch="$(mktemp -d)"
python3 build.py "$repo" "$repo/target" "$scratch/bench-repro"
python3 bench.py --binary "$scratch/bench-repro" --size 400 --dest "$scratch/repro-400"
python3 bench.py --binary "$scratch/bench-repro" --size 2000 --dest "$scratch/repro-2000"
python3 bench.py --binary "$scratch/bench-repro" --size 2000 --dest "$scratch/repro-split" --comparison
```

Run these commands from `tools/bench-source-store`. The locked dependencies must
be cached locally. `--size` is objects per rich TOML
file with the default eight shards, `--runs` defaults to five, `--jobs` to four.
The first two runs compare direct-to-file and 64 KiB-buffered XML; `--comparison`
trades direct export and single-file parse timings for a diagnostic split of join
into public `authoring::resolve` and the remaining `Store::join`. Join calls resolve
again, but on the second call the compact syntax has already been consumed. The
baseline `bench` binary uses `44291d2`; `bench-indexed` includes the line
index shipped in `f09c50d`. Pass checkouts of those revisions as `repo`;
artifact paths can be shared but use distinct output binary names.

The generator is self-contained (`bench.py`, standard-library Python). It writes
one compact TOML schema, eight rich TOML resources, and two resources each of YAML,
Markdown and Rust, for 15 files. Each TOML object contains string/boolean/integer/
real/date/XHTML/enum values, the other formats carry three common values, and all
objects get a hierarchy occurrence and a typed relation with a string attribute.
Relation targets point into another rich TOML shard (a ring), so the join exercises
cross-file objects and all four share the TOML types. Text is deterministic and
contains Unicode and XML escaping cases. The only edit replaces the first
`nominal value` with `updated value` (same byte length) in the first rich TOML file.

Every phase trial starts a fresh process. Per trial: baseline check, unchanged
check, one-file-edit check, edited export(s), and optionally the edited file
alone or the split join. The first check rebuilds the in-memory state, but OS
cache is warm (generated/recently written files on tmpfs). No parsed state is reused.
`load` includes file reads and parsing, `join` includes compact lowering and core
validation, export includes XML preflight/emission and file create/flush, and
process time includes startup, destruction and harness bookkeeping in the child.
The driver records elapsed wall time and peak child RSS using `wait4`; very small
measurements can inherit a floor from the Python parent before `exec`. RSS is
for the entire process and does not measure source-store bytes in isolation.

The benchmark excludes metadata/scan policies, CLI path guards and rename,
fsync, physical-disk cold I/O, and archive implementation costs. It uses synthetic
valid documents with fixed schema and evenly-sized files; it is not evidence about
large adopter projects, skewed inclusion graphs, error-path latency, real storage,
or policy execution. The raw logs retain variability. Compare XML SHA-256 across
builds/modes before claiming compatible output.

## Results

Linux 7.3.6-15-omarchy x86-64, Intel Core Ultra 7 355 (8 logical CPUs), 15 GiB
RAM, Rust 1.99.1, four loader workers, tmpfs. Numbers below are five-trial
medians. Small: 2,065,035 input bytes; 3,800 objects, 3,800 relations, 50,272 nodes.
Large: 10,328,773 input bytes; 19,000 objects, 19,000 relations, 251,072 nodes.
Raw output: [`results/`](results/).

| Corpus / build | Check | Load (ms) | Join (ms) | Process (ms) | Peak (MiB) |
|---|---|---:|---:|---:|---:|
| Small / pre-index | Initial | 68.04 | 103.18 | 182.95 | 94.82 |
| Small / pre-index | Unchanged | 68.95 | 103.53 | 183.34 | 94.70 |
| Small / pre-index | One-file edit | 67.66 | 103.70 | 188.26 | 95.65 |
| Small / indexed | Initial | 15.09 | 99.85 | 129.20 | 93.87 |
| Small / indexed | Unchanged | 14.85 | 98.73 | 126.28 | 94.54 |
| Small / indexed | One-file edit | 15.90 | 96.17 | 125.35 | 94.12 |
| Large / pre-index | Initial | 1364.62 | 474.07 | 1900.59 | 424.00 |
| Large / pre-index | Unchanged | 1368.55 | 478.55 | 1910.27 | 424.11 |
| Large / pre-index | One-file edit | 1376.46 | 479.46 | 1921.89 | 423.60 |
| Large / indexed | Initial | 77.96 | 469.25 | 608.19 | 424.29 |
| Large / indexed | Unchanged | 79.14 | 468.56 | 610.62 | 419.80 |
| Large / indexed | One-file edit | 77.22 | 470.52 | 612.17 | 419.96 |

Exporter phase only on pre-index build, direct vs 64 KiB buffered: small
870.67 vs 47.48 ms (12,869,606 bytes); large 4315.69 vs 247.29 ms
(64,329,858 bytes). Indexed buffered export was 48.59/241.51 ms respectively.
Throughout, both export modes and both builds matched XML SHA-256 for the
same edited corpus. An intentionally missing cross-source target also produced
the same diagnostic including `invalid/01-requirements.toml:7761..7775` in both.
`cargo test --release --locked --offline -p reqif-core source_locator` passed
both source-locator tests for the indexed build.

Splitting indexed join gave 69.25 ms compact lowering + 29.60 ms structural join
for the small corpus, 318.13 + 148.66 ms for the large corpus (component medians).
Isolating the large edited TOML file under the indexed build:
`for run in 1 2 3 4 5; do ./bench-indexed 4 parse indexed-2000/01-requirements.toml; done`
reported 26.923, 37.078, 27.669, 27.088, 26.568 ms (median 27.088 ms).

## Interpretation

Keep the heap `ResourceStore` → `Store::join` path. The file-local line index
removed the repeated full-prefix scan for source locators, cutting large-case
load by about 17× while leaving peak RSS in the same range. CLI file output
currently writes straight to the temporary file; the identical-output buffering
comparison suggests a separate small optimization with the existing atomic
publication and flush-error contract preserved.

Archives of the current parse boundary would contain both event-built local
arenas and deferred compact authoring syntax (including spans and symbolic
references). The normal join would still lower and validate against the whole
document. On the indexed large case, even free parse replacement would save at
most about 79 ms of the unchanged check (~13% of fresh-process time) or, keeping
the stand-alone edited file's parse cost, roughly 50 ms (~8%) on an edit. These
are phase-budget estimates, not measured archive benefits; real digest/key,
open/validate, and materialization costs consume that budget. This test neither
attributes the approximately 420 MiB process peak to a specific phase nor
establishes any archive-related RSS savings.

If actual adopters hit join or memory limits, profile compact lowering's
temporary syntax, source/path copies, lookup/ownership passes, and XHTML work
before designing persistent storage. An earlier borrowed source view or
focused in-process heap reuse could be tested without an archive format. Reusing
lowered data needs dependency tracking for defaults, definitions, types,
profiles, hierarchy, and relations; even unchanged source bytes can require
different lowering. A persistent boundary adds compatibility/versioning,
invalidation (including logical source/locator paths and relevant config),
corruption recovery, and fresh-process validation costs. Mmap alone leaves
the joining allocations if the same heap API is reconstructed. To revisit,
measure an adopter's repeated workflow, peak attribution, skewed edits and
real storage, and verify deterministic ordering, original diagnostics/byte
spans, one schema authority, equivalent generated IDs/locators and XML,
cross-resource validation, and no leakage of archive IDs through arena-local
public handles.

## CLI index and warm queries (S-0c7930f5)

From the workspace root, build the release CLI and run this benchmark into a
scratch directory:

```sh
cargo build --locked --release -p cargo-req
python3 tools/bench-source-store/query.py \
  --binary "${CARGO_TARGET_DIR:-target}/release/cargo-req" --dest "$(mktemp -d)"
```

Dec 30, 2026 on the host above, with four index loader workers:

| Corpus | Index rebuild (ms) | Exact get (ms) | Filtered neighbors (ms) |
|---|---:|---:|---:|
| Coverage demo (5 objects) | 23.98 | 1.37 | 1.37 |
| Mixed, 19,000 objects and 19,000 relations | 807.01 | 1.06 | 1.36 |

Build medians use five runs; query medians use 25 fresh CLI processes after a
warm-up. Timings include process startup and JSON serialization. Rebuilds
include source selection, load/join, and SQLite publication; they do not
include fixture generation. Plans used the `(document, id)` primary key and
the corresponding `(document, source_id)` or `(document, target_id)` endpoint
index. Neighbor ordering sorts only the matching edges. These are warm-cache
measurements, not cold-disk or arbitrary fan-out benchmarks.

## Declarative rule evaluation (S-c6639c8b)

From the workspace root, generate the same 19,000-object and 19,000-relation
corpus, then run the separately timed rule phase:

```sh
scratch="$(mktemp -d)"
PYTHONPATH=tools/bench-source-store python3 -c \
  'from bench import generate; from pathlib import Path; import sys; generate(Path(sys.argv[1]), 2000, 8)' \
  "$scratch/mixed-2000"
REQIF_POLICY_BENCH_FIXTURE="$scratch/mixed-2000" \
  cargo test --release --locked -p cargo-req --test policy_benchmark -- --ignored --nocapture
```

Dec 30, 2026 on the host above, the median of 25 release-mode trials was
**15.34 ms** for an explicit-text-presence rule and an exactly-one-outgoing-link
rule over all 19,000 objects. The measurement includes resolving both rules
and building the in-memory lookup for their related objects. It excludes
TOML policy parsing, source loading, join, and index publication; evaluation
reads the already-joined model without SQL. The fixture has no violations
and does not measure large diagnostic output.
