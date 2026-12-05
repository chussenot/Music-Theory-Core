---
title: Technical Debt
description: Known shortcomings of the current implementation, why each exists, and what would resolve it.
status: current
category: roadmap
tags:
  - roadmap
  - debt
---

# Technical debt

Shortcomings known today. Each has a reason it was accepted and a
condition under which it should be paid.

## Open items

### No `no_std` support

- **What.** The crate uses `std`, though it needs little of it:
  `String` in `Error::Parse`, `std::error::Error`, and floating-point
  functions (`powf`, `log2`) that are not in `core`.
- **Why accepted.** Both consumers run on `std`. Supporting `no_std`
  means a feature split and a floating-point shim (`libm`), which is a
  dependency decision.
- **Pay when.** A consumer targets an embedded device or a restricted
  plugin environment.
- **Shape of the fix.** A default `std` feature; `alloc` for the parse
  error; `libm` behind a feature for `tuning`.

### Allocation-freedom is documented, not enforced

- **What.** The documentation says value operations do not allocate.
  That is true by construction (no heap types in them), but no test
  would catch a regression.
- **Why accepted.** A counting allocator in a test needs `unsafe`
  (`GlobalAlloc`), which the crate forbids in its library code; it has
  to live in a separate test target.
- **Pay when.** Before chord types land in phase 2, because that is the
  first place an accidental `Vec` is plausible.
- **Shape of the fix.** An integration test with a counting global
  allocator asserting zero allocations across transposition, MIDI
  conversion, tuning and formatting into a fixed buffer.

### No `serde` support

- **What.** The types cannot be serialized without a wrapper.
- **Why accepted.** The wire format is a compatibility commitment
  (should a pitch serialize as `"F#4"` or as fields?), and no consumer
  has stated a need.
- **Pay when.** M Studio wants to persist pitches or send them over its
  control protocol.
- **Shape of the fix.** An optional `serde` feature, with spelled types
  as their text form and numeric types as numbers.

### Interval operators panic on overflow

- **What.** `Interval + Interval` panics outside ±1024 octaves.
- **Why accepted.** It mirrors integer arithmetic, `checked_add` exists,
  and the range is far beyond music. A `Result` from `+` is not
  expressible.
- **Pay when.** Not expected. Listed because it is the library's only
  panic on input.

### `transpose` and `Interval::new` are not `const`

- **What.** Constants such as "the fifth above F♯" cannot be computed in
  a `const`.
- **Why accepted.** Their arithmetic goes through checked integer
  conversions (`try_from`), which are trait methods and not callable in
  a `const fn`. Hand-written range checks would make them `const` at
  the cost of duplicated logic.
- **Pay when.** A consumer needs compile-time chord tables; phase 2 is
  the likely trigger.

### Benchmarks are not tracked

- **What.** Benchmarks exist and run, but nothing compares runs, so a
  slowdown would go unnoticed.
- **Why accepted.** The operations take nanoseconds and are not near any
  budget.
- **Pay when.** Phase 4: voicing search is the first algorithm with a
  real cost.

### Minimum Rust version is checked for the library only

- **What.** CI verifies that the library builds on Rust 1.82. Tests and
  benchmarks are built on stable only, because development dependencies
  raise their own minimums.
- **Why accepted.** The promise to consumers concerns the library.
- **Pay when.** Not planned.

### Documentation examples are full programs

- **What.** Every Rust example on the site has `use` lines and a `main`,
  which is noisier than a snippet.
- **Why accepted.** It is what lets the same file be a web page and a
  compiled test; hiding lines needs syntax that the site would render
  literally.
- **Pay when.** If a preprocessing step for the site is ever added.

### Not published

- **What.** The crate is used by path or git revision; it is not on
  crates.io.
- **Why accepted.** Before 1.0 the API moves, and the two consumers pin
  revisions anyway.
- **Pay when.** Phase 6.

## Resolved

| Item | Resolution |
|---|---|
| `Interval::simple` could overflow on extreme intervals | Found by a property test; the interval range is now defined on the name and closed under every operation |
| `Display` ignored width and alignment | Formatting goes through a padding helper; covered by tests |

## Not debt

Choices that look like omissions but are deliberate, recorded so they
are not "fixed" by accident:

- No `Default` on musical types ([API conventions](../reference/api-conventions.md#construction)).
- No `Ord` on `SpelledPitch` by sound alone; ordering is by sound and then by spelling, so that it agrees with `Eq`.
- No `From<MidiNote> for AbsolutePitch`: it would hide the octave convention.
- No global reference pitch.
