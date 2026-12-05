//! Tuning: from pitches to frequencies.
//!
//! Notation says which note; a tuning says what it sounds like. The two
//! are kept apart: no pitch type holds a frequency, and nothing here
//! looks at a spelling. A tuning maps an [`AbsolutePitch`] to a
//! [`Frequency`].
//!
//! One tuning is implemented: [`TwelveToneEqualTemperament`], with a
//! reference frequency the caller chooses. The [`Tuning`] trait is the
//! seam other systems will plug into; none of them exists yet.

use core::fmt;
use core::ops::{Add, Neg, Sub};

use crate::error::{Error, Quantity};
use crate::pitch::AbsolutePitch;

/// A frequency in hertz: finite and strictly positive.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Frequency(f64);

impl Frequency {
    /// 440 Hz, the standard concert pitch of A4 (ISO 16).
    pub const A440: Self = Self(440.0);

    /// A frequency of `hertz`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidFrequency`] unless `hertz` is finite and greater
    /// than zero.
    pub fn new(hertz: f64) -> Result<Self, Error> {
        if hertz.is_finite() && hertz > 0.0 {
            Ok(Self(hertz))
        } else {
            Err(Error::InvalidFrequency)
        }
    }

    /// The frequency in hertz.
    #[must_use]
    pub const fn hertz(self) -> f64 {
        self.0
    }

    /// The distance from this frequency up to `other`, in cents: negative
    /// if `other` is lower. An octave is 1200.
    #[must_use]
    pub fn cents_to(self, other: Self) -> Cents {
        Cents::new(1200.0 * (other.0 / self.0).log2())
    }

    /// The frequency `cents` away.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidFrequency`] if the result is no longer finite and
    /// positive: only for shifts of hundreds of octaves, or a `cents`
    /// that is not a number.
    pub fn shifted_by(self, cents: Cents) -> Result<Self, Error> {
        Self::new(self.0 * (cents.value() / 1200.0).exp2())
    }
}

/// Writes the number, formatted as the format string says, then the
/// unit: `{:.2}` gives `440.00 Hz`. A width pads the number, not the unit.
impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)?;
        f.write_str(" Hz")
    }
}

/// A pitch distance in cents: hundredths of an equal-tempered semitone,
/// 1200 to the octave. Signed, and not limited to a semitone.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Cents(f64);

impl Cents {
    /// No distance.
    pub const ZERO: Self = Self(0.0);

    /// A distance of `cents`.
    #[must_use]
    pub const fn new(cents: f64) -> Self {
        Self(cents)
    }

    /// The distance in cents.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}

impl Add for Cents {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Cents {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Cents {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// Writes the number, formatted as the format string says, then the
/// unit: `{:+.1}` gives `+13.7 cents`. A width pads the number, not the
/// unit.
impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)?;
        f.write_str(" cents")
    }
}

/// A tuning system: what frequency each pitch sounds at.
///
/// The trait is deliberately small. It is what an audio engine needs from
/// a tuning, and all that the systems planned beside equal temperament
/// have in common.
pub trait Tuning {
    /// The frequency of `pitch` in this tuning.
    fn frequency(&self, pitch: AbsolutePitch) -> Frequency;
}

/// Twelve-tone equal temperament: twelve equal semitones to the octave,
/// each a frequency ratio of the twelfth root of two.
///
/// The one free parameter is the frequency of A4. There is no default:
/// name the reference, [`Self::A440`] being the standard one.
///
/// ```
/// use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
/// use music_theory_core::AbsolutePitch;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let standard = TwelveToneEqualTemperament::A440;
/// assert_eq!(standard.frequency(AbsolutePitch::A4).hertz(), 440.0);
///
/// let baroque = TwelveToneEqualTemperament::new(Frequency::new(415.0)?);
/// assert_eq!(baroque.frequency(AbsolutePitch::A4).hertz(), 415.0);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwelveToneEqualTemperament {
    a4: Frequency,
}

impl TwelveToneEqualTemperament {
    /// Equal temperament at the standard concert pitch, A4 = 440 Hz.
    pub const A440: Self = Self {
        a4: Frequency::A440,
    };

    /// Equal temperament with A4 at `a4`.
    #[must_use]
    pub const fn new(a4: Frequency) -> Self {
        Self { a4 }
    }

    /// The frequency of A4.
    #[must_use]
    pub const fn a4(self) -> Frequency {
        self.a4
    }

    /// Where `frequency` falls on this tuning's scale, in semitones above
    /// C0 and fractions of one: 57.0 is A4, 57.5 a quarter tone above it.
    ///
    /// This is the continuous form of a pitch, for engines that take a
    /// fractional note number.
    #[must_use]
    pub fn semitones_from_c0(self, frequency: Frequency) -> f64 {
        f64::from(AbsolutePitch::A4.semitones_from_c0())
            + 12.0 * (frequency.hertz() / self.a4.hertz()).log2()
    }

    /// The pitch nearest to `frequency`, and how far the frequency is
    /// from it.
    ///
    /// The deviation is from -50 cents up to, but not including, +50: a
    /// frequency exactly halfway between two pitches goes to the higher
    /// one, as 50 cents flat.
    ///
    /// ```
    /// use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
    /// use music_theory_core::AbsolutePitch;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let tuning = TwelveToneEqualTemperament::A440;
    /// let (pitch, deviation) = tuning.nearest_pitch(Frequency::new(445.0)?)?;
    /// assert_eq!(pitch, AbsolutePitch::A4);
    /// assert!((deviation.value() - 19.56).abs() < 0.01);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the nearest pitch is beyond the range of
    /// [`AbsolutePitch`]: some 170 octaves from C0.
    pub fn nearest_pitch(self, frequency: Frequency) -> Result<(AbsolutePitch, Cents), Error> {
        let exact = self.semitones_from_c0(frequency);
        let nearest = (exact + 0.5).floor();
        let range = f64::from(AbsolutePitch::MIN.semitones_from_c0())
            ..=f64::from(AbsolutePitch::MAX.semitones_from_c0());
        if !range.contains(&nearest) {
            return Err(Error::out_of_range(Quantity::AbsolutePitch));
        }
        // Checked just above to be an integer within the pitch range.
        #[allow(clippy::cast_possible_truncation)]
        let pitch = AbsolutePitch::from_semitones_from_c0(nearest as i32)?;
        Ok((pitch, Cents::new((exact - nearest) * 100.0)))
    }
}

impl Tuning for TwelveToneEqualTemperament {
    fn frequency(&self, pitch: AbsolutePitch) -> Frequency {
        let semitones = f64::from(AbsolutePitch::A4.semitones_to(pitch));
        // At most 2105 semitones from A4, a ratio under 2^176: the
        // product stays finite and positive for any valid reference short
        // of the edges of `f64` itself, where it saturates.
        Frequency((self.a4.hertz() * (semitones / 12.0).exp2()).clamp(f64::MIN_POSITIVE, f64::MAX))
    }
}
