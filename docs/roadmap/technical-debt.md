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

### Chord identification recognizes two omissions only

- **What.** `chord::identify_partial` allows a missing fifth, and a
  missing eleventh in a thirteenth chord. A chord without its root or
  third, or with an extra note, is not read as its nearest neighbour.
  `harmony::identify` takes complete chords only.
- **Why accepted.** Each further omission multiplies the readings, and
  choosing among them needs a key or the neighbouring chords.
- **Pay when.** M Studio's analyzer meets rootless voicings in real
  playing.
- **Shape of the fix.** Partial readings ranked by `harmony::analyze`
  in the session's key, with the root allowed missing when another
  voice is known to play it.

### Key estimation reads a distribution

- **What.** `key::estimate` correlates pitch-class weights with fixed
  profiles. It has no order, no cadence, no modulation, and one set of
  profiles.
- **Why accepted.** It is the published baseline, deterministic and
  cheap, and its weakness (relative keys score close) is visible in the
  result.
- **Pay when.** M Studio shows a key for a passage and users see it
  flip between relatives.
- **Shape of the fix.** A windowed estimate with a penalty for changing
  key, and other profile sets as a parameter.

### Tunings have twelve notes and pure octaves

- **What.** `KeyboardTuning` stores twelve offsets and repeats at the
  octave; `RegularTuning` has pure octaves. No stretch tuning, no
  division of the octave other than twelve, no tuning files.
- **Pay when.** Sonomorph takes a tuning table and someone wants 19 or
  31 tones. That needs a pitch type that is not twelve-tone
  ([Future research](research.md)).

### Identification allocates and is linear in the tables

- **What.** `chord::identify` and `scale::identify` return a `Vec` and
  try every built-in entry on every root: about 250 ns and 650 ns on the
  reference machine.
- **Why accepted.** They run on a control thread, at the rate notes are
  played.
- **Pay when.** If identification is wanted per audio block, or the
  tables grow by an order of magnitude.
- **Shape of the fix.** A caller-supplied buffer or an iterator; a table
  indexed by pitch-class set.

### A voicing cannot cross its voices

- **What.** `Voicing` keeps its pitches sorted, so a voice is a position
  from the bottom. A tenor above an alto cannot be written, and `check`
  cannot report a crossing.
- **Why accepted.** Sorted pitches make equality, drops, rotations and
  voice-leading distance simple and unambiguous, and they are what a
  keyboard or a pad plays.
- **Pay when.** A consumer writes for named parts: a chorale, a string
  quartet.
- **Shape of the fix.** A second type that names its voices, converting
  to `Voicing`. Not a change to `Voicing`.

### Voicing search does not rank and works chord by chord

- **What.** `Search::voicings` lists what fits in pitch order, with no
  preference among the results. `leading_from` picks the closest
  voicing to the previous one, which is not always the least movement
  over a whole progression. The search's voices are on distinct
  pitches.
- **Why accepted.** Constraints are facts; preferences differ by
  instrument and style. A greedy step is predictable and cheap.
- **Pay when.** M Studio's arrangement assistant proposes voicings
  without a previous one to lead from, or voices long progressions.
- **Shape of the fix.** A cost with weighted terms the caller sets, and
  a shortest path over the candidates of each chord. The candidates and
  the distance exist.

### Motion checks are the common ones only

- **What.** `check` reports parallel fifths, octaves and unisons, and
  overlap. Not direct fifths and octaves, not perfect intervals reached
  by contrary motion.
- **Pay when.** A consumer teaches or enforces strict part writing.

### Harmonic analysis reads one chord at a time

- **What.** `harmony::analyze` knows the key and nothing else. It cannot
  prefer `V7/ii` because the next chord is `ii`, follow a change of key,
  or find the key in the first place.
- **Why accepted.** A reading that depends only on its inputs is
  testable chord by chord. Sequence-aware analysis needs a model of how
  keys change, which is a design of its own.
- **Pay when.** M Studio's analyzer shows harmonic context for a
  passage, not a chord.
- **Shape of the fix.** An analysis over a `Progression` of chords that
  re-ranks each chord's readings by its neighbours, built on `analyze`.

### Roman numerals have no inversion

- **What.** `RomanNumeral` holds no bass and reads no figured bass.
  `from_chord` drops the bass of the chord it is given.
- **Why accepted.** `I6` cannot mean both an added sixth and a first
  inversion, and figures name seventh chords whose quality depends on
  the key. [The reasoning](../reference/roman-numerals.md#what-is-not-read).
- **Pay when.** A consumer needs to store inversions in key-independent
  form: a bass line written in numerals.
- **Shape of the fix.** An optional bass degree on the numeral with its
  own notation, not figures.

### Progressions carry no time

- **What.** A `Progression` is an ordered list of numerals.
- **Why accepted.** No operation in the module uses time, and a
  duration type is a commitment to a unit and a metre.
- **Pay when.** Voicing or rhythm work needs a chord to last.

### Harmonic function is coarse

- **What.** Function comes from the degree of the root alone: a minor
  `v` is a dominant, and `bVII` has none.
- **Why accepted.** It is the uncontested core of the three-function
  model. Refinements differ between traditions.
- **Pay when.** A consumer wants to choose a tradition.

### Chord symbols: what is not read

- **What.** `alt`, polychords, lowercase roots, whitespace inside a
  symbol, and a few spellings (`Cm/maj7`, `C+9`) are refused.
  [The full list](../reference/chord-symbols.md).
- **Why accepted.** Each is either ambiguous or names a family of
  chords. Refusing is safer than guessing.
- **Pay when.** A consumer imports charts written by people.

### Chords and scales cannot be built in a `const`

- **What.** The built-in qualities and patterns are constants, but
  `ChordQuality::new`, `ScalePattern::new` and `Chord::new` are not
  `const fn`, so a consumer cannot declare its own as constants.
- **Why accepted.** They validate with loops over slices and sort,
  which is awkward in `const` at the minimum Rust version.
- **Pay when.** A consumer wants a static table of custom chords.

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
- **Pay when.** A consumer needs compile-time tables of transposed
  notes. The built-in chord and scale constants did not need it.

### Benchmarks are not tracked

- **What.** Benchmarks exist and run, but nothing compares runs, so a
  slowdown would go unnoticed.
- **Why accepted.** The operations take nanoseconds and are not near any
  budget.
- **Pay when.** Now due. Voicing search is the first algorithm with a
  real cost; its documented times are measured by hand
  ([cost and bounds](../modules/voicings.md#cost-and-bounds)).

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
| Allocation-freedom was documented, not enforced | `tests/allocation.rs` runs pitch, interval, MIDI, tuning, scale and chord operations, and formatting into a fixed buffer, under a counting allocator. The crate denies `unsafe`; that one test target allows it for the allocator |
| `Display` ignored width and alignment | Formatting goes through a padding helper; covered by tests |

## Not debt

Choices that look like omissions but are deliberate, recorded so they
are not "fixed" by accident:

- No `Default` on musical types ([API conventions](../reference/api-conventions.md#construction)).
- No `Ord` on `SpelledPitch` by sound alone; ordering is by sound and then by spelling, so that it agrees with `Eq`.
- No `From<MidiNote> for AbsolutePitch`: it would hide the octave convention.
- No global reference pitch.
