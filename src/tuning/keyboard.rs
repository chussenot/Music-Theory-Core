//! Tunings of twelve notes to the octave.

use super::{offset, Cents, Frequency, Tuning, TwelveToneEqualTemperament};
use crate::error::{Error, Quantity};
use crate::pitch::{AbsolutePitch, PitchClass};

/// The pitch class of A, the note every tuning here is referred to.
const A: usize = 9;

/// A tuning of twelve notes that repeats at the octave: what a keyboard
/// instrument has.
///
/// Each of the twelve pitch classes has a deviation from equal
/// temperament, and A4 sounds at the reference frequency. The
/// historical temperaments are built in; any other is given by its
/// fifths ([`from_circle_of_fifths`](Self::from_circle_of_fifths)) or by
/// its notes ([`from_cents`](Self::from_cents)).
///
/// ```
/// use music_theory_core::tuning::{Frequency, KeyboardTuning, Tuning};
/// use music_theory_core::SpelledPitch;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let meantone = KeyboardTuning::quarter_comma_meantone(Frequency::A440);
/// let pitch = |text: &str| -> Result<_, music_theory_core::Error> {
///     Ok(text.parse::<SpelledPitch>()?.to_absolute())
/// };
/// // The major third from C to E is pure: a ratio of 5 to 4.
/// let c = meantone.frequency(pitch("C4")?);
/// let e = meantone.frequency(pitch("E4")?);
/// assert!((e.hertz() / c.hertz() - 1.25).abs() < 1e-9);
/// assert_eq!(meantone.frequency(pitch("A4")?).hertz(), 440.0);
/// # Ok(())
/// # }
/// ```
///
/// A keyboard has one key for G♯ and A♭. The built-in tunings that have
/// to choose tune the black keys as C♯, E♭, F♯, G♯ and B♭, the usual
/// choice, which puts the wolf fifth between G♯ and E♭. For tunings that
/// keep the two apart, see [`RegularTuning`](super::RegularTuning).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyboardTuning {
    /// Cents from equal temperament for each pitch class; zero for A.
    deviations: [f64; 12],
    a4: Frequency,
}

impl KeyboardTuning {
    /// From the cents of each pitch class above C, in any octave.
    fn from_positions(positions: [f64; 12], a4: Frequency) -> Self {
        let mut deviations = [0.0; 12];
        for (class, deviation) in deviations.iter_mut().enumerate() {
            // Below twelve.
            #[allow(clippy::cast_precision_loss)]
            let equal = 100.0 * class as f64;
            *deviation = positions[class] - equal;
        }
        let reference = deviations[A];
        for deviation in &mut deviations {
            *deviation -= reference;
        }
        Self { deviations, a4 }
    }

    /// The tuning whose fifths have these sizes, going round the circle
    /// from C: C–G, G–D, D–A, A–E, E–B, B–F♯, F♯–C♯, C♯–G♯, G♯–E♭,
    /// E♭–B♭, B♭–F and F–C.
    ///
    /// This is how temperaments are specified: which fifths are pure,
    /// and which are narrowed by what share of a comma.
    ///
    /// ```
    /// use music_theory_core::tuning::{Cents, Frequency, KeyboardTuning};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// // Vallotti: six fifths from F to B narrowed by a sixth of the
    /// // Pythagorean comma, the other six pure.
    /// let pure = Cents::PURE_FIFTH;
    /// let narrow = pure - Cents::new(Cents::PYTHAGOREAN_COMMA.value() / 6.0);
    /// let fifths = [
    ///     narrow, narrow, narrow, narrow, narrow, pure, pure, pure, pure, pure, pure, narrow,
    /// ];
    /// let built = KeyboardTuning::from_circle_of_fifths(&fifths, Frequency::A440)?;
    /// assert_eq!(built, KeyboardTuning::vallotti(Frequency::A440));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidTuning`] unless every size is between 600 and 800
    /// cents and the twelve add up to seven octaves, within a millionth
    /// of a cent.
    pub fn from_circle_of_fifths(fifths: &[Cents; 12], a4: Frequency) -> Result<Self, Error> {
        let mut positions = [0.0; 12];
        let mut total = 0.0;
        let mut class = 0;
        for fifth in fifths {
            let size = fifth.value();
            if !(size > 600.0 && size < 800.0) {
                return Err(Error::InvalidTuning);
            }
            total += size;
            class = (class + 7) % 12;
            if class != 0 {
                positions[class] = total.rem_euclid(1200.0);
            }
        }
        if (total - 8400.0).abs() > 1e-6 {
            return Err(Error::InvalidTuning);
        }
        Ok(Self::from_positions(positions, a4))
    }

    /// The tuning whose twelve notes, from `tonic` upward by semitone,
    /// are these distances above it. The first is the tonic itself.
    ///
    /// This is how a just scale is given: from the ratios of its notes
    /// to the tonic.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidTuning`] unless the first distance is zero and
    /// the others rise, all below an octave.
    pub fn from_cents(
        tonic: PitchClass,
        notes: &[Cents; 12],
        a4: Frequency,
    ) -> Result<Self, Error> {
        let rising = notes
            .windows(2)
            .all(|pair| pair[0].value() < pair[1].value());
        if notes[0].value() != 0.0 || !rising || notes[11].value() >= 1200.0 {
            return Err(Error::InvalidTuning);
        }
        let mut positions = [0.0; 12];
        for (step, note) in notes.iter().enumerate() {
            let class = (usize::from(tonic.number()) + step) % 12;
            // Any octave will do: only the deviation from equal
            // temperament is kept. `step` is below twelve.
            #[allow(clippy::cast_precision_loss)]
            let equal = 100.0 * (class as f64 - step as f64);
            positions[class] = note.value() + equal;
        }
        Ok(Self::from_positions(positions, a4))
    }

    fn tempered(narrowed: [f64; 12], a4: Frequency) -> Self {
        let mut positions = [0.0; 12];
        let mut total = 0.0;
        let mut class = 0;
        for narrowing in narrowed {
            total += Cents::PURE_FIFTH.value() - narrowing;
            class = (class + 7) % 12;
            if class != 0 {
                positions[class] = total.rem_euclid(1200.0);
            }
        }
        Self::from_positions(positions, a4)
    }

    /// Twelve-tone equal temperament, as a keyboard tuning: every
    /// deviation is zero.
    #[must_use]
    pub fn equal(a4: Frequency) -> Self {
        Self {
            deviations: [0.0; 12],
            a4,
        }
    }

    /// Pythagorean tuning: eleven pure fifths from E♭ to G♯. The twelfth,
    /// from G♯ to E♭, is the wolf, narrow by a Pythagorean comma.
    #[must_use]
    pub fn pythagorean(a4: Frequency) -> Self {
        let mut narrowed = [0.0; 12];
        narrowed[8] = Cents::PYTHAGOREAN_COMMA.value();
        Self::tempered(narrowed, a4)
    }

    /// Quarter-comma meantone: eleven fifths from E♭ to G♯ each narrow
    /// by a quarter of the syntonic comma, which makes eight major thirds
    /// pure. The fifth from G♯ to E♭ is the wolf, some 36 cents wide.
    #[must_use]
    pub fn quarter_comma_meantone(a4: Frequency) -> Self {
        let quarter = Cents::SYNTONIC_COMMA.value() / 4.0;
        let mut narrowed = [quarter; 12];
        narrowed[8] = Cents::PYTHAGOREAN_COMMA.value() - 11.0 * quarter;
        Self::tempered(narrowed, a4)
    }

    /// Werckmeister's third temperament (1691): the fifths C–G, G–D, D–A
    /// and B–F♯ narrow by a quarter of the Pythagorean comma, the others
    /// pure. Every key is usable.
    #[must_use]
    pub fn werckmeister_iii(a4: Frequency) -> Self {
        let quarter = Cents::PYTHAGOREAN_COMMA.value() / 4.0;
        let mut narrowed = [0.0; 12];
        for index in [0, 1, 2, 5] {
            narrowed[index] = quarter;
        }
        Self::tempered(narrowed, a4)
    }

    /// Kirnberger's third temperament (1779): the fifths C–G, G–D, D–A
    /// and A–E narrow by a quarter of the syntonic comma, so that C–E is
    /// a pure third; F♯–C♯ narrow by a schisma; the others pure.
    #[must_use]
    pub fn kirnberger_iii(a4: Frequency) -> Self {
        let quarter = Cents::SYNTONIC_COMMA.value() / 4.0;
        let schisma = Cents::PYTHAGOREAN_COMMA.value() - Cents::SYNTONIC_COMMA.value();
        let mut narrowed = [0.0; 12];
        narrowed[..4].fill(quarter);
        narrowed[6] = schisma;
        Self::tempered(narrowed, a4)
    }

    /// Vallotti's temperament: the six fifths from F to B narrow by a
    /// sixth of the Pythagorean comma, the other six pure.
    #[must_use]
    pub fn vallotti(a4: Frequency) -> Self {
        let sixth = Cents::PYTHAGOREAN_COMMA.value() / 6.0;
        let mut narrowed = [0.0; 12];
        for index in [0, 1, 2, 3, 4, 11] {
            narrowed[index] = sixth;
        }
        Self::tempered(narrowed, a4)
    }

    /// A just scale on C, of ratios with no prime above five: 1, 16/15,
    /// 9/8, 6/5, 5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5 and 15/8.
    ///
    /// Its major triads on C, F and G and its minor triads on A and E
    /// are pure. It is one just scale among several; the triad on D is
    /// not pure, and no twelve notes make every triad so. For another
    /// tonic use [`transposed_to`](Self::transposed_to), and for other
    /// ratios [`from_cents`](Self::from_cents).
    #[must_use]
    pub fn just(a4: Frequency) -> Self {
        const RATIOS: [(f64, f64); 12] = [
            (1.0, 1.0),
            (16.0, 15.0),
            (9.0, 8.0),
            (6.0, 5.0),
            (5.0, 4.0),
            (4.0, 3.0),
            (45.0, 32.0),
            (3.0, 2.0),
            (8.0, 5.0),
            (5.0, 3.0),
            (9.0, 5.0),
            (15.0, 8.0),
        ];
        let mut positions = [0.0; 12];
        for (position, (numerator, denominator)) in positions.iter_mut().zip(RATIOS) {
            *position = 1200.0 * (numerator / denominator).log2();
        }
        Self::from_positions(positions, a4)
    }

    /// The same tuning moved so that what was on C is on `tonic`: the
    /// just scale of D, a temperament centred on another key. A4 keeps
    /// the reference frequency.
    #[must_use]
    pub fn transposed_to(self, tonic: PitchClass) -> Self {
        let shift = usize::from(tonic.number());
        let mut deviations = [0.0; 12];
        for (class, deviation) in deviations.iter_mut().enumerate() {
            *deviation = self.deviations[(class + 12 - shift) % 12];
        }
        let reference = deviations[A];
        for deviation in &mut deviations {
            *deviation -= reference;
        }
        Self {
            deviations,
            a4: self.a4,
        }
    }

    /// The frequency of A4.
    #[must_use]
    pub const fn a4(self) -> Frequency {
        self.a4
    }

    /// How far `class` is from where equal temperament at the same A4
    /// puts it. Zero for A.
    ///
    /// This is what a synthesizer's tuning table or a per-note pitch
    /// bend takes.
    #[must_use]
    pub const fn deviation(self, class: PitchClass) -> Cents {
        Cents::new(self.deviations[class.number() as usize])
    }

    /// The pitch nearest to `frequency` in this tuning, and how far the
    /// frequency is from it. Between two pitches equally near, the lower
    /// is taken.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the nearest pitch is beyond the range of
    /// [`AbsolutePitch`].
    pub fn nearest_pitch(self, frequency: Frequency) -> Result<(AbsolutePitch, Cents), Error> {
        let equal = TwelveToneEqualTemperament::new(self.a4);
        let (centre, _) = equal.nearest_pitch(frequency)?;
        let mut best: Option<(AbsolutePitch, Cents)> = None;
        for step in -6..=6 {
            let Some(pitch) = centre.transpose(step) else {
                continue;
            };
            let deviation = self.frequency(pitch).cents_to(frequency);
            if best.is_none_or(|(_, least)| deviation.value().abs() < least.value().abs()) {
                best = Some((pitch, deviation));
            }
        }
        best.ok_or(Error::out_of_range(Quantity::AbsolutePitch))
    }
}

impl Tuning for KeyboardTuning {
    fn frequency(&self, pitch: AbsolutePitch) -> Frequency {
        let semitones = f64::from(AbsolutePitch::A4.semitones_to(pitch));
        let deviation = self.deviations[usize::from(pitch.pitch_class().number())];
        offset(self.a4, 100.0 * semitones + deviation)
    }
}
