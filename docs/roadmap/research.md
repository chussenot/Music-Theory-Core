---
title: Future Research
description: Open design questions and areas beyond the current roadmap, with the options under consideration.
status: draft
category: roadmap
tags:
  - roadmap
  - research
---

# Future research

Questions without a settled answer. Nothing here is committed; items
move to the [roadmap](roadmap.md) when a design is chosen.

## Tunings that depend on spelling

In twelve-tone equal temperament G♯ and A♭ have one frequency. In
meantone and just intonation they differ, by about 41 cents in
quarter-comma meantone. The `Tuning` trait takes an `AbsolutePitch`,
which has already discarded the spelling.

Decided in phase 5, by taking two of the three options at once:

- twelve keys per octave, with the tuning choosing one spelling per
  key: `KeyboardTuning`, which is what Sonomorph and any MIDI
  instrument need;
- a second trait taking a `SpelledPitch`: `SpelledTuning`, implemented
  by `RegularTuning` and, ignoring the spelling, by every `Tuning`.

Making `Tuning` generic over the pitch type was rejected: one name, but
every signature that mentions a tuning would carry a parameter.

Still open: just intonation that chooses its commas from the harmony,
which is neither a table nor a function of the spelling.

## Pitch outside twelve tones

Quarter tones, 19- and 31-tone equal temperament, and scales that do
not repeat at the octave do not fit `PitchClass` (0 to 11) or
`AbsolutePitch` (semitones).

- Generalizing the existing types by a "divisions" parameter would cost
  every twelve-tone user a parameter they never vary.
- A parallel family of types for *n*-tone systems keeps the common case
  simple and duplicates some logic.
- Frequencies and cents already cover the sounding side; the open part
  is notation and arithmetic.

The current view is the parallel family, and only when a consumer asks.

## Chord identification under ambiguity

C–E–G–A is C6 and Am7 in first inversion. Any identification returns
candidates; the question is how to rank them.

- By bass note alone: simple, predictable, often what a player means.
- By a fixed preference over qualities: deterministic, somewhat
  arbitrary.
- By key or by the surrounding progression: best results, needs
  context, and must stay deterministic.

Decided so far: the first two, in that order. `chord::identify` puts
readings rooted on the bass first, then follows a fixed order of
qualities. Still open: how context enters without making the result
depend on hidden state.

## Spelling from context

Choosing between F♯ and G♭ for a bare MIDI note given a key is done:
`Key::spell`, by a fixed rule. Doing it for a whole passage without a
stated key is a research topic with published algorithms (pitch
spelling by line-of-fifths proximity among them). Worth doing only if M
Studio displays notation.

## Voice-leading search

Finding the smoothest connection between two chords is a small
assignment problem; over a whole progression it is a shortest-path
search whose cost grows with the number of candidate voicings per
chord. The first half is done: total semitones, then the largest
movement, between two [voicings](../modules/voicings.md#voice-leading),
with range and spacing as hard constraints and a budget as the bound.
Still open: the path over a whole progression, whether other norms earn
a place, and a cost for a voicing on its own.

## Rhythm and time

The library has no notion of time. Melody analysis (contour, motifs)
can be done on pitch sequences alone, but sequences in the musical
sense and anything metric need durations. Whether durations belong in
this crate or in a sibling is open; the present leaning is a sibling,
to keep this one about pitch.

## Notation beyond text

Staff position, clefs, key-signature rendering and beaming belong to an
engraving layer. The library could expose what such a layer needs
(staff step of a spelled pitch, accidentals implied by a key) without
drawing anything. Scope to be drawn when a consumer needs it.

## Traditions other than Western tonal harmony

Maqam, raga, gamelan tunings and others are not variations on
major and minor; modelling them as "scales with unusual intervals"
would misrepresent them. They need their own concepts (jins, shruti,
pathet) and intonation. Out of scope until someone with the knowledge
and a use for it drives the design.

## Decided against

| Idea | Reason |
|---|---|
| A global reference frequency or octave convention | Hidden state makes results depend on call order ([principles](../architecture/principles.md)) |
| Treating enharmonic names as equal | Loses the information that makes spelling correct |
| Audio or MIDI I/O in this crate | Belongs to the applications ([module boundaries](../architecture/module-boundaries.md)) |
| A `Note` type bundling pitch, duration and velocity | Mixes theory with performance data |
