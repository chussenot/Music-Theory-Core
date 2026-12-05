---
title: Terminology
description: A glossary of the musical and technical terms used in the library and its documentation.
status: current
category: reference
tags:
  - reference
  - glossary
---

# Terminology

Terms as this documentation uses them. Where a term names a type, the
type is given.

## Pitch

| Term | Meaning |
|---|---|
| **Absolute pitch** | A pitch class in a specific octave, without a spelling. `AbsolutePitch`. Not the perceptual ability of the same name. |
| **Accidental** | A sign that raises or lowers a letter by semitones: sharp, flat, natural, and their doubles. `Accidental`. |
| **Enharmonic** | Of two notes or intervals: spelled differently, sounding the same in twelve-tone equal temperament. C♯ and D♭. |
| **Letter** | One of A to G: a position on the staff. `NoteLetter`. |
| **Line of fifths** | Note names ordered by perfect fifths: … B♭ F C G D A E B F♯ … Unlike the circle of fifths, it does not close. |
| **Middle C** | The C near the middle of the piano; C4 in scientific pitch notation; MIDI note 60. |
| **Note name** | A letter and an accidental, without an octave. `NoteName`. |
| **Octave** | The interval between a pitch and the one at double its frequency; also the number identifying a register. |
| **Pitch class** | All pitches a whole number of octaves apart, as one thing: "C" regardless of octave or spelling. `PitchClass`. |
| **Scientific pitch notation** | The octave numbering in which middle C is C4 and octaves change at C. The library's internal convention. |
| **Spelled pitch** | A note name in an octave. `SpelledPitch`. |
| **Spelling** | The choice of letter and accidental for a pitch. |

## Intervals

| Term | Meaning |
|---|---|
| **Compound interval** | An interval wider than an octave: ninth, eleventh, thirteenth. |
| **Diatonic step** | The distance between adjacent letters, whatever the accidentals. C to D is one step. |
| **Interval** | The distance between two pitches, as diatonic steps and semitones. `Interval`. |
| **Interval class** | An interval reduced to within an octave and folded with its inversion: 0 to 6 semitones. |
| **Interval number** | Diatonic steps plus one: a *third* spans two steps. |
| **Inversion** (of an interval) | What remains of the octave: a third inverts to a sixth. |
| **Quality** | Perfect, major, minor, augmented or diminished. `IntervalQuality`. |
| **Semitone** | The smallest step in the twelve-tone system; a half step. A *diatonic* semitone changes letter (E–F); a *chromatic* one does not (F–F♯). |
| **Simple interval** | An interval of an octave or less. |
| **Tritone** | Six semitones, half an octave; spelled as an augmented fourth or a diminished fifth. |

## Chords, scales and harmony

All of them name things the library implements.

| Term | Meaning |
|---|---|
| **Bass** | The lowest sounding note of a chord. Not necessarily the root. |
| **Cadence** | A harmonic formula that closes a phrase. |
| **Chord quality** | The structure of a chord: major, minor seventh, and so on. |
| **Applied chord** | A chord read in the key of a degree other than the tonic: V7/ii. Also *secondary* chord. |
| **Borrowed chord** | A chord taken from the parallel key. Also *modal interchange*. |
| **Degree** | A note's position in a scale, counted from the tonic. In a key the library measures it against the major scale: ♭3. |
| **Diatonic** | Belonging to the key or scale in use. |
| **Extension** | A chord tone beyond the seventh: ninth, eleventh, thirteenth. |
| **Harmonic function** | A chord's role in a key: tonic, predominant or dominant. |
| **Inversion** (of a chord) | A chord with a tone other than its root in the bass. |
| **Key** | A tonic and a mode, defining a set of notes and their relations. |
| **Key signature** | The sharps or flats a key is written with. |
| **Leading tone** | The seventh degree a semitone below the tonic. |
| **Mode** | A scale obtained by starting another scale from a different degree. |
| **Parallel key** | The key of the other mode on the same tonic: C major and C minor. |
| **Relative key** | The key of the other mode with the same signature: C major and A minor. |
| **Roman numeral** | A chord named by the scale degree of its root: V, ii, vii°. |
| **Secondary dominant** | The dominant of a chord other than the tonic. |
| **Root** | The note a chord is built on and named after. |
| **Slash chord** | A chord written with an explicit bass: C/E. |
| **Tonic** | The first degree of a scale; the note a key is named after. |
| **Tritone substitution** | Replacing a dominant seventh chord by the one a tritone away, which has the same third and seventh. |
| **Close position** | A voicing that fits within an octave. |
| **Drop voicing** | A close voicing with one or two voices, counted from the top, an octave lower: drop 2, drop 3, drop 2 and 4. |
| **Overlap** | A voice moving past the previous pitch of its neighbour. |
| **Rootless voicing** | A voicing without the root, which another instrument plays. |
| **Voice leading** | How each note of one chord moves to a note of the next. |
| **Voicing** | A specific arrangement of a chord's tones in register. |

## Tuning

| Term | Meaning |
|---|---|
| **A440** | The convention that A4 is 440 Hz; ISO 16. |
| **Cent** | A hundredth of an equal-tempered semitone; 1200 to the octave. `tuning::Cents`. |
| **Concert pitch** | The reference frequency an ensemble tunes to. |
| **Equal temperament** | A tuning that divides the octave into equal steps. With twelve steps: 12-TET. |
| **Comma** | The small interval by which two ways of reaching a note disagree: twelve fifths and seven octaves (Pythagorean), four fifths and a major third (syntonic). |
| **Just intonation** | Tuning by simple whole-number frequency ratios. |
| **Meantone** | A tuning whose fifths are narrowed so that major thirds are pure or nearly so. |
| **Regular tuning** | A tuning in which every fifth has the same size. |
| **Wolf** | The interval left badly out of tune where a chain of fifths is closed into twelve notes. |
| **Temperament** | A tuning that adjusts pure intervals so that more keys are usable. |
| **Tuning** | A rule assigning a frequency to each pitch. `tuning::Tuning`. |

## MIDI

| Term | Meaning |
|---|---|
| **Data byte** | A MIDI byte with its high bit clear, carrying a 7-bit value. |
| **Note number** | A key, 0 to 127; 60 is middle C. `midi::MidiNote`. |
| **Octave convention** | Which octave number a system gives middle C: C3, C4 or C5. `midi::OctaveConvention`. |
| **Pitch bend** | A 14-bit channel message moving pitch continuously; centre 8192. `midi::PitchBend`. |
| **Pitch bend range** | How far a full bend moves the pitch; set by registered parameter 0. `midi::PitchBendRange`. |
| **Velocity** | How hard a key was struck, 1 to 127. A performance parameter, not part of a pitch. |

## Software

| Term | Meaning |
|---|---|
| **Convention** | A choice that could reasonably differ between systems. The library takes conventions as arguments. |
| **Realtime-safe** | Does not allocate, lock, or take unbounded time; usable in an audio callback. |
| **Round trip** | Converting a value to another form and back, expecting the original. |
| **Total** | Of a function: defined for every input of its type; cannot fail. |
