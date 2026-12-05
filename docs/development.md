---
title: Development
description: Building, testing and documenting Music Theory Core locally, and what the continuous integration checks.
status: current
category: overview
tags:
  - development
  - testing
  - documentation
---

# Development

## Requirements

- Rust 1.82 or later, with `rustfmt` and `clippy`. The crate has no
  runtime dependency and needs no C compiler.
- Python 3 with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/),
  only to build this site.

## The checks

These five commands are what continuous integration runs. A change is
ready when all of them pass.

```sh
cargo fmt --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
mkdocs build --strict
```

`cargo test` runs five kinds of test:

| Where | What |
|---|---|
| `tests/pitch.rs`, `interval.rs`, `midi.rs`, `tuning.rs`, `chord.rs`, `scale.rs`, `key.rs`, `harmony.rs`, `progression.rs`, `voicing.rs`, `temperaments.rs`, `analysis.rs` |
| `tests/consumers.rs` | What M Studio and Sonomorph compute today, reproduced with the library: their scale tables, pad mapping, bend scaling, chord symbols, key names and fractional pitches. |
| `tests/api.rs` | That every public type is a thread-safe plain value, and the error a standard error. | Behaviour, edge cases and error paths of each module, against values from theory textbooks and published tables. |
| `tests/properties.rs`, `structure_properties.rs` | Laws over generated values ([proptest](https://docs.rs/proptest)): round trips, group laws, agreement with independent models. |
| `tests/allocation.rs` | Value operations under a counting allocator: they must not allocate. The only place `unsafe` is allowed. |
| `tests/docs.rs` | The documentation's own structure: front matter, navigation, and the list of pages compiled as doctests. |
| Doctests | Every example in the API documentation and on this site. |

## Examples and benchmarks

```sh
cargo run --example notes
cargo run --example intervals
cargo run --example midi_and_frequency
cargo run --example chords
cargo run --example scales
cargo run --example keys
cargo run --example progressions
cargo run --example voicings
cargo run --example temperaments
cargo run --example analysis
cargo bench
```

The benchmarks ([criterion](https://docs.rs/criterion)) cover pitch
conversion, interval calculation, parsing, scales, chords, keys, harmony and voicings. Use them to compare two
revisions on one machine.

## The documentation site

```sh
pip install -r requirements-docs.txt
mkdocs serve          # live preview at http://127.0.0.1:8000
mkdocs build --strict # what CI runs: warnings are errors
```

The site is deployed to GitHub Pages by `.github/workflows/docs.yml` on
every push to `main`.

### Adding a page

1. Create the Markdown file under `docs/`, in the directory of its
   category, starting with the front matter every page carries:

    ```yaml
    ---
    title: Chord Model
    description: One sentence saying what the page covers.
    status: draft
    category: module
    tags:
      - chords
    ---
    ```

2. Add it to `nav` in `mkdocs.yml`.
3. Add it to the `pages!` list in `src/lib.rs`, so its Rust examples are
   compiled.

`tests/docs.rs` fails if any of the three is missing or inconsistent.
The front matter fields are:

| Field | Values |
|---|---|
| `title`, `description` | Free text; the description is one sentence. |
| `status` | `current`, `draft` or `planned` ([meaning](index.md#how-these-pages-are-kept-honest)). |
| `category` | `overview`, `architecture`, `concept`, `module`, `guide`, `integration`, `reference` or `roadmap`; it matches the directory. |
| `tags` | A list of lower-case keywords. |

### Writing examples

A Rust block on a page is a complete program: it has its `use` lines and
a `main`, because it is compiled as it stands. Blocks in other languages
(`toml`, `sh`, `text`, `mermaid`) are left alone.

## Commits and releases

Commit messages follow [Conventional
Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`,
`docs:`, `test:`, `chore:`, with `!` after the type for a breaking
change. [Cocogitto](https://docs.cocogitto.io/) reads them to choose
the next version (`cog.toml`).

`CHANGELOG.md` is written by hand, in the Keep a Changelog format:
describe each change under `## [Unreleased]` in the same change as the
code. A release does not generate it.

```bash
cog bump --auto
git push origin main --follow-tags
```

`cog bump` sets the version in `Cargo.toml`, turns `## [Unreleased]`
into a dated section for the version, commits, and tags the commit with
the bare version (`0.1.0`).

## Conventions

- Public items carry documentation; `missing_docs` is a warning and CI
  treats warnings as errors.
- `unsafe` is forbidden in the crate.
- Integer conversions are either lossless (`From`) or checked; the three
  `clippy::cast_*` lints are on, and each exception states why it holds.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/).
