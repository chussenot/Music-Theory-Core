//! Reading and writing the quality part of a chord symbol.
//!
//! The two directions are designed together: whatever [`write_quality`]
//! writes, [`parse_quality`] reads back as the same quality, for every
//! valid quality. A property test holds them to that.

use core::fmt;

use super::quality::{alteration, ChordQuality};
use crate::interval::{Interval, IntervalQuality};
use crate::pitch::Accidental;

use Interval as I;

/// The major or perfect interval with this number.
fn natural(number: u16) -> Option<Interval> {
    Interval::new(IntervalQuality::Perfect, number)
        .or_else(|_| Interval::new(IntervalQuality::Major, number))
        .ok()
}

/// The natural interval with this number, raised or lowered.
fn altered(number: u16, semitones: i32) -> Option<Interval> {
    let natural = natural(number)?;
    Interval::from_steps_and_semitones(natural.steps(), natural.semitones() + semitones).ok()
}

/// The tones of a chord while its symbol is read or written: more room
/// than a quality has, so that a symbol can add a tone before it removes
/// another.
#[derive(Clone, Copy)]
struct Tones {
    list: [Interval; Tones::CAPACITY],
    len: usize,
}

impl Tones {
    const CAPACITY: usize = 16;

    fn new(intervals: &[Interval]) -> Self {
        let mut list = [I::PERFECT_UNISON; Self::CAPACITY];
        list[..intervals.len()].copy_from_slice(intervals);
        Self {
            list,
            len: intervals.len(),
        }
    }

    fn as_slice(&self) -> &[Interval] {
        &self.list[..self.len]
    }

    fn has(&self, interval: Interval) -> bool {
        self.as_slice().contains(&interval)
    }

    /// Adds a tone. `None` if it is already there or there is no room.
    fn insert(&mut self, interval: Interval) -> Option<()> {
        if self.has(interval) || self.len == Self::CAPACITY {
            return None;
        }
        self.list[self.len] = interval;
        self.len += 1;
        Some(())
    }

    /// Removes every tone `matches` selects; says whether there was one.
    fn remove(&mut self, matches: impl Fn(Interval) -> bool) -> bool {
        let before = self.len;
        let mut kept = 0;
        for index in 0..before {
            if !matches(self.list[index]) {
                self.list[kept] = self.list[index];
                kept += 1;
            }
        }
        self.len = kept;
        kept < before
    }

    /// Removes one tone; says whether it was there.
    fn take(&mut self, interval: Interval) -> bool {
        self.remove(|tone| tone == interval)
    }

    fn remove_number(&mut self, number: u16) {
        self.remove(|tone| tone.number() == number);
    }
}

/// A cursor over the text of a symbol.
struct Reader<'a>(&'a str);

impl<'a> Reader<'a> {
    /// Skips the punctuation that groups modifiers without meaning
    /// anything: `C7(b9, #11)`.
    fn skip_grouping(&mut self) {
        self.0 = self.0.trim_start_matches(['(', ')', ',']);
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip_grouping();
        match self.0.strip_prefix(token) {
            Some(rest) => {
                self.0 = rest;
                true
            }
            None => false,
        }
    }

    fn eat_any(&mut self, tokens: &[&str]) -> bool {
        tokens.iter().any(|token| self.eat(token))
    }

    /// Reads a decimal number.
    fn number(&mut self) -> Option<u16> {
        self.skip_grouping();
        let digits = self.0.len()
            - self
                .0
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .len();
        let (number, rest) = self.0.split_at(digits);
        self.0 = rest;
        number.parse().ok()
    }

    /// Reads sharps or flats, as semitones: 0 if there are none.
    fn accidental(&mut self) -> Option<i32> {
        self.skip_grouping();
        let (accidental, rest) = Accidental::split_prefix(self.0)?;
        self.0 = rest;
        Some(i32::from(accidental.semitones()))
    }

    fn is_empty(&mut self) -> bool {
        self.skip_grouping();
        self.0.is_empty()
    }
}

/// Reads "major" as a marker of the seventh: `maj`, `M`, `Δ`. Returns
/// whether it was there, and whether it implies a seventh on its own, as
/// the triangle does.
fn major_marker(reader: &mut Reader<'_>) -> (bool, bool) {
    if reader.eat_any(&["maj", "Maj", "M"]) {
        (true, false)
    } else if reader.eat_any(&["Δ", "△"]) {
        (true, true)
    } else {
        (false, false)
    }
}

/// Where a quality is written, which decides how its third is read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Context {
    /// After the root of a chord symbol: the third is major unless the
    /// text says otherwise.
    ChordSymbol,
    /// After an upper-case Roman numeral: as a chord symbol, and `o`
    /// also means diminished.
    UpperNumeral,
    /// After a lower-case Roman numeral: the third is minor without the
    /// text saying so.
    LowerNumeral,
}

/// Reads the quality part of a chord symbol.
pub(super) fn parse_quality(text: &str) -> Option<ChordQuality> {
    parse_quality_in(text, Context::ChordSymbol)
}

/// Reads a quality as it is written in `context`.
pub(crate) fn parse_quality_in(text: &str, context: Context) -> Option<ChordQuality> {
    let mut reader = Reader(text);
    let lower = context == Context::LowerNumeral;
    if text == "5" && !lower {
        return Some(ChordQuality::POWER);
    }
    let diminished_tokens: &[&str] = if context == Context::ChordSymbol {
        &["dim", "°"]
    } else {
        &["dim", "°", "o"]
    };

    let mut tones = Tones::new(&[I::PERFECT_UNISON, I::MAJOR_THIRD, I::PERFECT_FIFTH]);
    let replace = |tones: &mut Tones, from: Interval, to: Interval| {
        tones.take(from);
        tones.insert(to)
    };

    // The triad, and whether a seventh would be major.
    let mut diminished = false;
    let mut extensions = true;
    let (mut major, mut implied) = major_marker(&mut reader);
    if !major {
        if reader.eat_any(&["min", "m", "-"]) {
            replace(&mut tones, I::MAJOR_THIRD, I::MINOR_THIRD)?;
            (major, implied) = major_marker(&mut reader);
        } else if reader.eat_any(diminished_tokens) {
            replace(&mut tones, I::MAJOR_THIRD, I::MINOR_THIRD)?;
            replace(&mut tones, I::PERFECT_FIFTH, I::DIMINISHED_FIFTH)?;
            diminished = true;
        } else if reader.eat("ø") {
            replace(&mut tones, I::MAJOR_THIRD, I::MINOR_THIRD)?;
            replace(&mut tones, I::PERFECT_FIFTH, I::DIMINISHED_FIFTH)?;
            tones.insert(I::MINOR_SEVENTH)?;
            reader.eat("7");
            extensions = false;
        } else if reader.eat_any(&["aug", "+"]) {
            replace(&mut tones, I::PERFECT_FIFTH, I::AUGMENTED_FIFTH)?;
            (major, implied) = major_marker(&mut reader);
        }
    }
    // A lower-case numeral is a minor chord by its case alone.
    if lower && tones.has(I::MAJOR_THIRD) {
        replace(&mut tones, I::MAJOR_THIRD, I::MINOR_THIRD)?;
    }

    // The sixth, or the seventh and the thirds stacked above it.
    if diminished {
        if reader.eat("7") {
            tones.insert(I::DIMINISHED_SEVENTH)?;
        }
    } else if extensions {
        let seventh = if major {
            I::MAJOR_SEVENTH
        } else {
            I::MINOR_SEVENTH
        };
        let stacked: &[Interval] = if reader.eat("13") {
            &[
                seventh,
                I::MAJOR_NINTH,
                I::PERFECT_ELEVENTH,
                I::MAJOR_THIRTEENTH,
            ]
        } else if reader.eat("11") {
            &[seventh, I::MAJOR_NINTH, I::PERFECT_ELEVENTH]
        } else if reader.eat_any(&["6/9", "69"]) {
            &[I::MAJOR_SIXTH, I::MAJOR_NINTH]
        } else if reader.eat("9") {
            &[seventh, I::MAJOR_NINTH]
        } else if reader.eat("7") {
            &[seventh]
        } else if reader.eat("6") {
            &[I::MAJOR_SIXTH]
        } else if implied {
            &[I::MAJOR_SEVENTH]
        } else {
            &[]
        };
        for &interval in stacked {
            tones.insert(interval)?;
        }
    }

    // Modifiers, in any order.
    while !reader.is_empty() {
        if reader.eat("sus2") {
            tones.remove_number(3);
            tones.insert(I::MAJOR_SECOND)?;
        } else if reader.eat_any(&["sus4", "sus"]) {
            tones.remove_number(3);
            tones.insert(I::PERFECT_FOURTH)?;
        } else if reader.eat("add") {
            let semitones = reader.accidental()?;
            let number = reader.number()?;
            tones.insert(altered(number, semitones)?)?;
        } else if reader.eat_any(&["no", "omit"]) {
            let number = reader.number().filter(|number| matches!(number, 3 | 5))?;
            tones.remove_number(number);
        } else {
            // An alteration: the natural tone gives way to the altered.
            let semitones = reader.accidental().filter(|&semitones| semitones != 0)?;
            let number = reader
                .number()
                .filter(|number| matches!(number, 5 | 9 | 11 | 13))?;
            tones.take(natural(number)?);
            tones.insert(altered(number, semitones)?)?;
        }
    }
    ChordQuality::new(tones.as_slice()).ok()
}

/// Writes an accidental of `semitones` followed by `number`.
fn write_degree(
    out: &mut dyn fmt::Write,
    semitones: i32,
    number: u16,
    unicode: bool,
) -> fmt::Result {
    let sign = match (semitones > 0, unicode) {
        (true, false) => '#',
        (true, true) => '♯',
        (false, false) => 'b',
        (false, true) => '♭',
    };
    for _ in 0..semitones.abs() {
        out.write_char(sign)?;
    }
    write!(out, "{number}")
}

/// Writes the quality part of a chord symbol.
pub(crate) fn write_quality(
    quality: ChordQuality,
    out: &mut dyn fmt::Write,
    unicode: bool,
) -> fmt::Result {
    if quality == ChordQuality::POWER {
        return out.write_char('5');
    }
    // What the symbol has yet to account for.
    let mut rest = Tones::new(quality.intervals());
    rest.take(I::PERFECT_UNISON);

    let has = |interval| quality.contains(interval);
    let major_third = has(I::MAJOR_THIRD);
    let minor_third = has(I::MINOR_THIRD) && !major_third;
    let seventh = [I::MINOR_SEVENTH, I::MAJOR_SEVENTH]
        .into_iter()
        .find(|&interval| has(interval));
    let fifth_only = |fifth| {
        [I::DIMINISHED_FIFTH, I::PERFECT_FIFTH, I::AUGMENTED_FIFTH]
            .into_iter()
            .all(|interval| has(interval) == (interval == fifth))
    };

    // Whether anything stands between the root and what comes next: a
    // bare "b5" after a root would read as part of its name.
    let mut written = false;
    let mut missing_third = false;
    let mut missing_fifth = false;

    if minor_third && seventh.is_none() && fifth_only(I::DIMINISHED_FIFTH) {
        out.write_str("dim")?;
        rest.take(I::MINOR_THIRD);
        rest.take(I::DIMINISHED_FIFTH);
        if rest.take(I::DIMINISHED_SEVENTH) {
            out.write_char('7')?;
        }
    } else if major_third && seventh.is_none() && fifth_only(I::AUGMENTED_FIFTH) {
        out.write_str("aug")?;
        rest.take(I::MAJOR_THIRD);
        rest.take(I::AUGMENTED_FIFTH);
    } else {
        // The third.
        if minor_third {
            out.write_char('m')?;
            written = true;
        }
        rest.take(I::MAJOR_THIRD);
        if minor_third {
            rest.take(I::MINOR_THIRD);
        }

        // The seventh with the thirds above it, or the sixth.
        let ninth = has(I::MAJOR_NINTH);
        let eleventh = has(I::PERFECT_ELEVENTH);
        let thirteenth = has(I::MAJOR_THIRTEENTH);
        if let Some(seventh) = seventh {
            let any_ninth = ninth || has(I::MINOR_NINTH) || has(I::AUGMENTED_NINTH);
            let any_eleventh = eleventh || has(I::AUGMENTED_ELEVENTH);
            let highest = if thirteenth && any_ninth && any_eleventh {
                13
            } else if eleventh && any_ninth {
                11
            } else if ninth {
                9
            } else {
                7
            };
            rest.take(seventh);
            for (number, interval) in [
                (9, I::MAJOR_NINTH),
                (11, I::PERFECT_ELEVENTH),
                (13, I::MAJOR_THIRTEENTH),
            ] {
                if number <= highest {
                    rest.take(interval);
                }
            }
            match (seventh == I::MAJOR_SEVENTH, minor_third) {
                (true, true) => write!(out, "(maj{highest})")?,
                (true, false) => write!(out, "maj{highest}")?,
                (false, _) => write!(out, "{highest}")?,
            }
            written = true;
        } else if rest.take(I::MAJOR_SIXTH) {
            out.write_char('6')?;
            if rest.take(I::MAJOR_NINTH) {
                out.write_str("/9")?;
            }
            written = true;
        }

        // A suspension in place of the third.
        if !major_third && !minor_third {
            if rest.take(I::PERFECT_FOURTH) {
                out.write_str("sus4")?;
                written = true;
            } else if rest.take(I::MAJOR_SECOND) {
                out.write_str("sus2")?;
                written = true;
            } else {
                missing_third = true;
            }
        }

        // Alterations: of the fifth, and of the thirds above a seventh
        // where the natural one is absent.
        let mut alterations = [(0, 0); 6];
        let mut count = 0;
        let mut alter = |rest: &mut Tones, interval: Interval| {
            if rest.take(interval) {
                alterations[count] = (alteration(interval), interval.number());
                count += 1;
            }
        };
        if !rest.take(I::PERFECT_FIFTH) {
            let before = rest.len;
            alter(&mut rest, I::DIMINISHED_FIFTH);
            alter(&mut rest, I::AUGMENTED_FIFTH);
            missing_fifth = rest.len == before;
        }
        if seventh.is_some() {
            if !ninth {
                alter(&mut rest, I::MINOR_NINTH);
                alter(&mut rest, I::AUGMENTED_NINTH);
            }
            if !eleventh {
                alter(&mut rest, I::AUGMENTED_ELEVENTH);
            }
            if !thirteenth {
                alter(&mut rest, I::MINOR_THIRTEENTH);
            }
        }
        if count > 0 {
            if !written {
                out.write_char('(')?;
            }
            for &(semitones, number) in &alterations[..count] {
                write_degree(out, semitones, number, unicode)?;
            }
            if !written {
                out.write_char(')')?;
            }
        }
    }

    // Omissions before additions: "no3" removes every third, so one that
    // is added must come after it.
    if missing_third {
        out.write_str("no3")?;
    }
    if missing_fifth {
        out.write_str("no5")?;
    }
    for &interval in rest.as_slice() {
        out.write_str("add")?;
        write_degree(out, alteration(interval), interval.number(), unicode)?;
    }
    Ok(())
}
