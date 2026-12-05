---
title: Dependency Graph
description: The dependencies between the library's modules, on other crates, and between the three projects.
status: current
category: architecture
tags:
  - architecture
  - dependencies
---

# Dependency graph

## Between modules

Solid boxes are implemented. Dashed boxes are planned; their edges are
the dependencies they will be allowed.

```mermaid
flowchart BT
    pitch["pitch"]
    interval["interval"]
    midi["midi"]
    tuning["tuning"]
    chord["chord"]
    scale["scale"]
    key["key"]
    harmony["harmony"]
    progression["progression"]
    voicing["voicing"]:::planned
    analysis["analysis"]:::planned

    interval <--> pitch
    midi --> pitch
    midi --> tuning
    tuning --> pitch
    chord --> interval
    chord --> pitch
    scale --> interval
    scale --> pitch
    key --> scale
    harmony --> chord
    harmony --> scale
    harmony --> key
    progression --> harmony
    progression --> key
    voicing -.-> chord
    analysis -.-> progression
    analysis -.-> voicing

    classDef planned stroke-dasharray: 5 5
```

Notes on the edges that exist:

- `pitch` and `interval` depend on each other: transposing a pitch takes
  an interval, and an interval is measured between two pitches. They are
  one layer in two files.
- `midi` uses `tuning::Cents` for pitch bend, which is the only
  dependency between the two.
- `chord` and `scale` use `pitch` and `interval` and do not know each
  other.
- `key` builds on `scale`. `harmony` is the first module that uses
  `chord`, `scale` and `key` together, and `progression` reaches chords
  only through it. Edges to `pitch` and `interval`, which every module
  has, are left out above `chord` and `scale`.
- Nothing depends on `midi`. No musical concept is defined in terms of
  a MIDI number.

## On other crates

| Kind | Crates | Why |
|---|---|---|
| Runtime | *none* | The library is arithmetic on small types. |
| Development | `proptest` | Property tests. |
| Development | `criterion` | Benchmarks. |
| Documentation | `mkdocs-material` (Python) | This site; not a Cargo dependency. |

The standard library is used for `String` in parse errors, for
`std::error::Error`, and for the floating-point functions of the
`tuning` module. A `no_std` build is not supported today; what it would
take is listed under [technical debt](../roadmap/technical-debt.md).

## Between projects

```mermaid
flowchart LR
    mstudio["M Studio"] --> core["Music Theory Core"]
    mstudio --> sonomorph["Sonomorph"]
    sonomorph -.->|"only if a use case is validated"| core
```

The direction is fixed: applications depend on the library, never the
reverse, and Sonomorph never depends on M Studio. There is no cycle to
break because none can form: Music Theory Core has no dependency at all.
