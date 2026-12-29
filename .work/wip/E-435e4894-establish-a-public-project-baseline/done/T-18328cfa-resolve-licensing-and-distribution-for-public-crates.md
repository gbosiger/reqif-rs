---
{
  "id": "T-18328cfa",
  "kind": "task",
  "title": "Resolve licensing and distribution for public crates",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [
    "T-82487d68"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Resolve licensing and distribution for public crates

Record the maintainer's license and distribution decisions so downstream projects know whether and how they can use the crates.

## Scope

The maintainer selected Git tags as the release channel and MIT OR Apache-2.0
for project-owned material. Use T-82487d68 as the original audit, and verify
the current Git distribution against the decisions recorded in T-86c45927 and
the S-Core attribution work in T-1ec23708. Repository visibility is managed by
the maintainer.

## Acceptance criteria

- [x] A tagged source archive contains both project license texts and the
  separate terms for vendored material, including the S-Core notice and its
  attribution for generated files.
- [x] The README identifies Git tags as the release channel, and the CLI install
  and library quickstart work from the same existing tag in a clean consumer.

## Verification

The `v0.1.2` source archive and the post-authoring tree both include
`LICENSE-MIT`, `LICENSE-APACHE`, the S-Core `LICENSE` and `NOTICE` alongside the
metamodel and its three generated files, and the separate Worktree Tickets
and Rust skill licenses. All eight product crates report
`MIT OR Apache-2.0` in Cargo metadata. Git tags distribute the source tree;
there is no project-provided binary archive.

Independent review matched the archived S-Core license, notice and metamodel
byte-for-byte to pinned upstream revision `40d544022a5fb0ff7c72cb5b3912d9c01d034b0e`.
The generator's `check` passed in the archive.

In a fresh Cargo Git cache on Rust 1.91, an authenticated install of `cargo-req`
from GitHub at `v0.1.2` checked a standalone TOML document, exported it, and
checked the resulting XML. A separate Cargo workspace ran the documented
two-fragment library example using `reqif-core` and `reqif-toml` pinned to that
same remote tag. Its lockfile resolved both crates to `386beea`. Anonymous
installation is pending public repository access.


## Acceptance record

2026-12-29T11:14:25+00:00 — agent: Independent Git archive audit verified both project texts and all separate notices, including byte-identical pinned S-Core inputs and generator check. Fresh authenticated Git CLI install and standalone library consumer passed at v0.1.2 on Rust 1.91. Documentation records Git-tag distribution and Git authentication setup.
