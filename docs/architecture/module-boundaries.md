---
title: Module Boundaries
description: What each module owns, what it must not do, and where the library ends.
status: current
category: architecture
tags:
  - architecture
  - modules
---

# Module boundaries

## Implemented modules

| Module | Owns | Does not own |
|---|---|---|
| `pitch` | Letters, accidentals, note names, spelled pitches, pitch classes and sets of them, absolute pitches; spelling and respelling; parsing and formatting of notes | Frequencies, MIDI numbers, anything with a duration |
| `interval` | Intervals as steps and semitones; quality, number, direction; inversion, reduction, interval class; the arithmetic of transposition | Chord or scale structures built from intervals |
| `midi` | Note numbers, octave labelling conventions, pitch bend values and ranges | Ports, devices, messages on a wire, timing, channels |
| `tuning` | Frequencies, cents, the `Tuning` and `SpelledTuning` traits, equal temperament, twelve-key temperaments and just scales, regular tunings | Divisions other than twelve; tuning files; choosing a spelling |
| `chord` | Chord qualities as sets of intervals, chords on a root with an optional bass, inversions, chord symbols, identification from pitch classes | Octaves, doubling and register (a voicing); a chord's role in a key |
| `scale` | Scale patterns, scales on a tonic, degrees, modes by rotation, identification from pitch classes | Keys and signatures; which scale fits a chord |
| `key` | Major and minor keys, signatures, related keys, degrees against the major scale, spelling by key | Chords; finding the key from notes |
| `harmony` | Roman numerals, the chords of a scale, function, substitution rules, the reading of a chord in a key | Sequences of chords; time |
| `progression` | Sequences of Roman numerals, their realization in a key, cadences | Durations and metre; voicing |
| `voicing` | Pitches in octaves, the positions of a chord, search under constraints, voice-leading distance, motion checks | Keys; instruments; time |

Four rules hold between them:

- `pitch` and `interval` know about each other and about nothing else.
  They are the notation layer.
- `midi` and `tuning` read the unspelled pitch types. Nothing in `pitch`
  or `interval` refers to them, so the notation layer can be reasoned
  about, and tested, without either.
- `chord` and `scale` build on the notation layer and not on each other.
  What relates them (the chords of a scale, the scales of a chord)
  belongs to `harmony`.
- `key` knows scales and not chords; `harmony` is where chords, scales
  and keys meet; `progression` sees chords only through `harmony`.

## Planned modules

The planned module has a page under [Modules](../modules/analysis.md)
with its scope. Its boundary is fixed now so that the foundation
does not have to change when they arrive:

| Module | Will own | Builds on |
|---|---|---|
| `analysis` | Harmonic analysis that follows a passage through changes of key; melody. Identification, key estimation and the reading of one chord already live in `chord`, `scale`, `key` and `harmony` | All of the above |

A module may depend on those listed in its row and below it, never on
one above. `analysis` is last because it only reads the others.

## Where the library ends

These belong to an application, and a request to add one here is a
request for a different crate:

| Not here | Belongs to |
|---|---|
| MIDI ports, device discovery, hot-plug, message parsing | M Studio |
| ALSA, JACK, PipeWire, any audio I/O | Sonomorph, M Studio |
| Synthesis, DSP, sample playback, rendering | Sonomorph |
| A sequencer, a clock, transport, tempo maps | M Studio |
| User interface, hardware control surfaces | M Studio |
| Score file formats (`.score`, ABC, MusicXML, Standard MIDI Files) | The application that reads or writes them |
| Machine-learning models | Out of scope |

The test for a borderline case: *does it need to know what time it is,
or talk to the operating system?* If so, it is not music theory.
