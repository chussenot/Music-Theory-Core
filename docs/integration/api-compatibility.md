---
title: Public API and Compatibility
description: What the public API is, how it is versioned, what may change before 1.0, and how consumers should pin the library.
status: current
category: integration
tags:
  - integration
  - api
  - versioning
---

# Public API and compatibility

## What the public API is

Everything `pub` and documented in the crate, as shown by `cargo doc`:

| Path | Items |
|---|---|
| `music_theory_core` | The pitch and interval types, and `Error`, `Notation`, `Quantity` |
| `music_theory_core::pitch` | `NoteLetter`, `Accidental`, `NoteName`, `SpelledPitch`, `PitchClass`, `PitchClassSet`, `AbsolutePitch`, `SpellingPreference` |
| `music_theory_core::interval` | `Interval`, `IntervalQuality`, `Direction`, `Consonance` |
| `music_theory_core::midi` | `MidiNote`, `OctaveConvention`, `PitchBend`, `PitchBendRange` |
| `music_theory_core::tuning` | `Frequency`, `Cents`, `Tuning`, `SpelledTuning`, `TwelveToneEqualTemperament`, `KeyboardTuning`, `RegularTuning` |
| `music_theory_core::chord` | `Chord`, `ChordQuality`, `identify`, `identify_partial` and their results |
| `music_theory_core::scale` | `ScalePattern`, `Scale`, `identify` and its result |
| `music_theory_core::key` | `Key`, `Mode`, `KeySignature`, `Degree`, `estimate` and its result |
| `music_theory_core::harmony` | `RomanNumeral`, `Function`, `analyze`, `identify`, `scales_for` and their results |
| `music_theory_core::progression` | `Progression`, `Cadence`, `CadenceKind` |
| `music_theory_core::voicing` | `Voicing`, `Search`, `VoiceLeading`, `check` and their results |

The following are part of the contract as much as the signatures are:

- **Text formats.** What `Display` writes and `FromStr` accepts for each
  type ([notation conventions](../reference/notation.md)). Consumers
  store these strings in files.
- **Ranges.** The documented range of each type
  ([data model](../architecture/data-model.md#types-and-invariants)).
- **Rounding rules.** Ties in `nearest_pitch` go up; `from_cents` rounds
  to nearest.
- **Ordering.** The order of `SpelledPitch`.

Not part of the contract: the text of error messages, the `Debug`
output of any type, and exact floating-point results beyond the
tolerances the documentation states.

## Versioning

The crate follows [Semantic Versioning](https://semver.org/). It is at
**0.1.0**, tagged `0.1.0`, which under SemVer means the API is not yet
stable.

| Change | Before 1.0 | From 1.0 |
|---|---|---|
| Breaking change to the public API or the contract above | Minor version (0.1 → 0.2) | Major version |
| New functionality, backwards compatible | Patch or minor | Minor |
| Bug fix | Patch | Patch |

A bug fix that changes a wrong result is a fix, not a breaking change,
even though output changes. It will be called out in the changelog.

### What is likely to change before 1.0

Stated plainly so that consumers can plan:

| Area | Expectation |
|---|---|
| Pitch and interval types | Stable in shape. Additions likely; removals unlikely. |
| `Tuning`, `SpelledTuning` | Stable. Both can be implemented outside the crate. |
| `Error`, `Notation`, `Quantity` | New variants will be added. `#[non_exhaustive]`: match with a wildcard arm. |
| `harmony::Source`, `voicing::FindingKind`, `progression::CadenceKind` | Same: `#[non_exhaustive]`. |
| Results of identification, estimation and search (`ChordMatch`, `ScaleMatch`, `KeyEstimate`, `Analysis`, `ChordScale`, `Cadence`, `Found`, `Led`, `PartialChordMatch`) | Fields may be added. `#[non_exhaustive]`: read the fields; do not build one or destructure it without `..`. |
| `IntervalQuality`, `Direction`, `Consonance`, `SpellingPreference`, `key::Mode`, `harmony::Function`, `voicing::RootlessForm` | Exhaustive on purpose. A new variant would be a breaking change. |
| Rankings | The *order* of results from `identify`, `estimate` and `scales_for` may be refined. The rules are documented with each function. |
| Module layout | Existing paths stay. |

The reasons are in the [API review](api-review.md).

### Forward-compatible matching

```rust
use music_theory_core::{Error, SpelledPitch};

fn describe(input: &str) -> String {
    match input.parse::<SpelledPitch>() {
        Ok(pitch) => format!("{pitch}"),
        Err(Error::Parse { input, .. }) => format!("cannot read {input:?}"),
        // `Error` is non-exhaustive: keep a wildcard arm.
        Err(other) => format!("{other}"),
    }
}

fn main() {
    assert_eq!(describe("C#4"), "C#4");
    assert_eq!(describe("H4"), "cannot read \"H4\"");
}
```

## Minimum supported Rust version

**Rust 1.82**, declared as `rust-version` in `Cargo.toml` and checked in
continuous integration. Raising it is a minor-version change before 1.0
and will be announced in the changelog. Edition 2021.

## Feature flags

There are none. The crate has one configuration.

Flags will be introduced only for optional *dependencies*, never to
switch behaviour. The candidate is `serde`; it is not implemented, and
neither consumer serializes a music type today
([API review](api-review.md#what-was-looked-at-and-left)). When flags
exist they will be additive: enabling one never changes or removes
existing behaviour.

## Dependencies

No runtime dependency. This is a commitment for the core types: the
modules listed above will stay dependency-free. If a
future module needs a dependency, it will sit behind a feature flag.

## How to depend on it

The crate is not on crates.io. Depend on the Git repository, at the
commit of a release tag:

```toml
[dependencies.music-theory-core]
git = "https://github.com/chussenot/Music-Theory-Core"
# Tag 0.1.0
rev = "fa3dae8d0274cecaa2ee476fb9dded64edff2d34"
```

Releases are tagged with the bare version: `0.1.0`. Pin the tag's
commit by `rev`, and name the tag in a comment: a commit cannot move,
a tag can be moved and a branch always does. This is the same practice
M Studio follows for Sonomorph.

## Thread safety

All public types are `Send + Sync`, and no function has side effects or
shared state. This is part of the contract.

## Platform support

The crate is pure Rust on `std` and has no platform-specific code. It is
tested on Linux x86-64 in continuous integration. Floating-point results
in the tuning module may differ in the last bits on other platforms.
`no_std` is not supported
([technical debt](../roadmap/technical-debt.md)).

## Deprecation

From 1.0, an item is deprecated with `#[deprecated]` for at least one
minor version before removal in the next major. Before 1.0, removals
happen at minor versions and are listed in the changelog with their
replacement.
