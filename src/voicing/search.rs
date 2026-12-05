//! The voicings of a chord that fit explicit constraints.

use super::{sounding_at, Voicing, FILL};
use crate::chord::Chord;
use crate::error::Error;
use crate::interval::Interval;
use crate::pitch::{NoteName, PitchClassSet, SpelledPitch};

/// The results of a search, and whether they are all there are.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Found<T> {
    /// The results, in the order the search documents.
    pub items: Vec<T>,
    /// Whether the search saw every voicing that fits. It is `false`
    /// when the search stopped at its [limit](Search::limit) with more
    /// to list, or ran out of its [budget](Search::budget).
    pub exhaustive: bool,
}

/// A voicing reached from another, with the movement it takes: a result
/// of [`Search::leading_from`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Led {
    /// The voicing arrived on.
    pub voicing: Voicing,
    /// The total movement to it, in semitones:
    /// [`VoiceLeading::distance`](super::VoiceLeading::distance).
    pub distance: u32,
    /// The largest movement of one voice, in semitones.
    pub largest: u32,
}

/// A search for the voicings of a chord.
///
/// The chord, the number of voices and the range are given at the
/// start; the other constraints are added one by one. A voicing fits
/// when:
///
/// - it has exactly the number of voices asked for, on distinct
///   pitches, all within the range;
/// - every tone of the chord sounds at least once, except those made
///   [optional](Self::optional) or left [out](Self::without); a tone may
///   sound in several octaves;
/// - its lowest voice is the bass of the chord, unless
///   [any tone may be](Self::any_bass); a bass that is not a chord tone
///   sounds in the lowest voice only;
/// - neighbouring voices are no farther apart than
///   [`max_gap`](Self::max_gap) and [`max_bass_gap`](Self::max_bass_gap)
///   allow, and the whole no wider than [`max_span`](Self::max_span).
///
/// The search is exhaustive within those constraints and has no notion
/// of a good voicing beyond them: no instrument, no hand, no style.
///
/// ```
/// use music_theory_core::chord::Chord;
/// use music_theory_core::voicing::Search;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let chord: Chord = "G7".parse()?;
/// let found = Search::new(chord, 4, "G2".parse()?, "G4".parse()?)?
///     .max_span(16)
///     .max_gap(9)
///     .voicings();
/// let listed: Vec<String> = found.items.iter().map(|voicing| voicing.to_string()).collect();
/// assert_eq!(
///     listed,
///     ["G2 B2 D3 F3", "G2 D3 F3 B3", "G3 B3 D4 F4"]
/// );
/// assert!(found.exhaustive);
/// # Ok(())
/// # }
/// ```
///
/// # Cost
///
/// The search tries pitches voice by voice from the bottom and abandons
/// a start as soon as it breaks a constraint. Its work grows with the
/// number of ways of choosing the voices among the chord's pitches in
/// the range: a few hundred for four voices over three octaves, millions
/// for eight voices over a piano. Two numbers bound it. The
/// [limit](Self::limit) caps the results, and the [budget](Self::budget)
/// caps the pitches tried, so a search always ends, and says in
/// [`Found::exhaustive`] whether it saw everything. Neither depends on
/// the clock: the same search gives the same answer everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Search {
    chord: Chord,
    voices: usize,
    lowest: i32,
    highest: i32,
    max_gap: Option<u8>,
    max_bass_gap: Option<u8>,
    max_span: Option<u8>,
    optional: PitchClassSet,
    excluded: PitchClassSet,
    any_bass: bool,
    limit: usize,
    budget: usize,
}

impl Search {
    /// The limit on results of a new search.
    pub const DEFAULT_LIMIT: usize = 256;
    /// The budget of a new search, in pitches tried.
    pub const DEFAULT_BUDGET: usize = 100_000;

    /// A search for voicings of `chord` with `voices` voices, none
    /// sounding below `lowest` or above `highest`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidVoicing`] if `voices` is zero or more than
    /// [`Voicing::MAX_VOICES`], or if `lowest` sounds above `highest`.
    pub fn new(
        chord: Chord,
        voices: usize,
        lowest: SpelledPitch,
        highest: SpelledPitch,
    ) -> Result<Self, Error> {
        let (lowest, highest) = (lowest.semitones_from_c0(), highest.semitones_from_c0());
        if voices == 0 || voices > Voicing::MAX_VOICES || lowest > highest {
            return Err(Error::InvalidVoicing);
        }
        Ok(Self {
            chord,
            voices,
            lowest,
            highest,
            max_gap: None,
            max_bass_gap: None,
            max_span: None,
            optional: PitchClassSet::EMPTY,
            excluded: PitchClassSet::EMPTY,
            any_bass: false,
            limit: Self::DEFAULT_LIMIT,
            budget: Self::DEFAULT_BUDGET,
        })
    }

    /// At most `semitones` between neighbouring voices, the lowest pair
    /// excepted.
    #[must_use]
    pub const fn max_gap(mut self, semitones: u8) -> Self {
        self.max_gap = Some(semitones);
        self
    }

    /// At most `semitones` between the two lowest voices.
    #[must_use]
    pub const fn max_bass_gap(mut self, semitones: u8) -> Self {
        self.max_bass_gap = Some(semitones);
        self
    }

    /// At most `semitones` from the lowest voice to the highest.
    #[must_use]
    pub const fn max_span(mut self, semitones: u8) -> Self {
        self.max_span = Some(semitones);
        self
    }

    /// The chord tone at `interval` above the root may be left out: the
    /// fifth, say, to fit a ninth chord in four voices. An interval the
    /// chord does not have changes nothing.
    #[must_use]
    pub fn optional(mut self, interval: Interval) -> Self {
        if let Some(tone) = self.tone_at(interval) {
            self.optional = self.optional.with(tone.pitch_class());
        }
        self
    }

    /// The chord tone at `interval` above the root is left out. It still
    /// sounds in the lowest voice if it is the bass of the chord and the
    /// bass is required.
    #[must_use]
    pub fn without(mut self, interval: Interval) -> Self {
        if let Some(tone) = self.tone_at(interval) {
            self.excluded = self.excluded.with(tone.pitch_class());
        }
        self
    }

    /// The lowest voice may be any tone of the chord. A bass that is
    /// not a chord tone is then not voiced at all.
    #[must_use]
    pub const fn any_bass(mut self) -> Self {
        self.any_bass = true;
        self
    }

    /// At most `limit` results.
    #[must_use]
    pub const fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// At most `budget` pitches tried before the search gives up and
    /// returns what it has.
    #[must_use]
    pub const fn budget(mut self, budget: usize) -> Self {
        self.budget = budget;
        self
    }

    fn tone_at(&self, interval: Interval) -> Option<NoteName> {
        let index = self
            .chord
            .quality()
            .intervals()
            .iter()
            .position(|&candidate| candidate == interval)?;
        self.chord.tones().nth(index)
    }

    /// The voicings that fit, from the lowest: ordered by their lowest
    /// voice, then by the next voice up, and so on.
    ///
    /// The list stops at the [limit](Self::limit).
    #[must_use]
    pub fn voicings(&self) -> Found<Voicing> {
        self.enumerate(self.limit)
    }

    /// The voicings that fit, from the one that moves least from
    /// `from`.
    ///
    /// Each is measured with [`Voicing::leading_to`]. They are ordered
    /// by total movement, then by the largest movement of one voice,
    /// then as [`voicings`](Self::voicings) orders them. The
    /// [limit](Self::limit) is applied after ranking, so the first
    /// result is the closest voicing there is whenever the search is
    /// exhaustive.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::voicing::{Search, Voicing};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let dm7: Voicing = "D3 F3 A3 C4".parse()?;
    /// let g7: Chord = "G7".parse()?;
    /// let found = Search::new(g7, 4, "C2".parse()?, "C5".parse()?)?
    ///     .any_bass()
    ///     .limit(1)
    ///     .leading_from(&dm7);
    /// let closest = found.items[0];
    /// assert_eq!(closest.voicing.to_string(), "D3 F3 G3 B3");
    /// assert_eq!(closest.distance, 3);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn leading_from(&self, from: &Voicing) -> Found<Led> {
        let found = self.enumerate(usize::MAX);
        let mut items: Vec<Led> = found
            .items
            .into_iter()
            .map(|voicing| {
                let leading = from.leading_to(&voicing);
                Led {
                    voicing,
                    distance: leading.distance(),
                    largest: leading.largest(),
                }
            })
            .collect();
        // Stable: equal movements keep the order of `voicings`.
        items.sort_by_key(|led| (led.distance, led.largest));
        let exhaustive = found.exhaustive;
        items.truncate(self.limit);
        Found { items, exhaustive }
    }

    fn enumerate(&self, limit: usize) -> Found<Voicing> {
        let mut names = [None; 12];
        let mut required = PitchClassSet::EMPTY;
        for tone in self.chord.tones() {
            let class = tone.pitch_class();
            if !self.excluded.contains(class) {
                names[usize::from(class.number())] = Some(tone);
                if !self.optional.contains(class) {
                    required = required.with(class);
                }
            }
        }
        let bass = (!self.any_bass).then(|| self.chord.bass());
        let mut walk = Walk {
            search: self,
            names,
            bass,
            limit,
            budget: self.budget,
            exhaustive: true,
            pitches: [FILL; Voicing::MAX_VOICES],
            items: Vec::new(),
        };
        walk.voice(0, required);
        Found {
            items: walk.items,
            exhaustive: walk.exhaustive,
        }
    }
}

/// The state of one enumeration.
struct Walk<'a> {
    search: &'a Search,
    /// The chord tone to voice for each pitch class above the bass.
    names: [Option<NoteName>; 12],
    /// The note the lowest voice must be, if any.
    bass: Option<NoteName>,
    limit: usize,
    budget: usize,
    exhaustive: bool,
    pitches: [SpelledPitch; Voicing::MAX_VOICES],
    items: Vec<Voicing>,
}

impl Walk<'_> {
    /// Places voice `index` and those above it. `missing` holds the
    /// tones that must still sound. Returns `false` to stop the search.
    fn voice(&mut self, index: usize, missing: PitchClassSet) -> bool {
        let search = self.search;
        if missing.len() > search.voices - index {
            return true;
        }
        if index == search.voices {
            if self.items.len() == self.limit {
                self.exhaustive = false;
                return false;
            }
            if let Ok(voicing) = Voicing::new(&self.pitches[..index]) {
                self.items.push(voicing);
            }
            return true;
        }
        let (mut first, mut last) = (search.lowest, search.highest);
        if index > 0 {
            let below = self.pitches[index - 1].semitones_from_c0();
            first = below + 1;
            let gap = if index == 1 {
                search.max_bass_gap
            } else {
                search.max_gap
            };
            if let Some(gap) = gap {
                last = last.min(below + i32::from(gap));
            }
            if let Some(span) = search.max_span {
                last = last.min(self.pitches[0].semitones_from_c0() + i32::from(span));
            }
        }
        for semitones in first..=last {
            let class = crate::pitch::PitchClass::from_semitones(semitones);
            let name = match (index, self.bass) {
                (0, Some(bass)) => (bass.pitch_class() == class).then_some(bass),
                _ => self.names[usize::from(class.number())],
            };
            let Some(pitch) = name.and_then(|name| sounding_at(name, semitones)) else {
                continue;
            };
            if self.budget == 0 {
                self.exhaustive = false;
                return false;
            }
            self.budget -= 1;
            self.pitches[index] = pitch;
            if !self.voice(index + 1, missing.without(class)) {
                return false;
            }
        }
        true
    }
}
