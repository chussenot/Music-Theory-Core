//! The movement from one voicing to the next: how far the voices move,
//! and the motions that styles of part writing single out.

use super::Voicing;

/// The most pairs a voice leading between two voicings can have.
const MAX_MOVEMENTS: usize = 2 * Voicing::MAX_VOICES - 1;

/// One voice of a [`VoiceLeading`]: a voice of the first voicing going
/// to a voice of the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Movement {
    from: u8,
    to: u8,
    semitones: i16,
}

impl Movement {
    /// The voice it leaves, counted from the bottom of the first
    /// voicing, from 0.
    #[must_use]
    pub const fn from(self) -> usize {
        self.from as usize
    }

    /// The voice it arrives on, counted from the bottom of the second
    /// voicing, from 0.
    #[must_use]
    pub const fn to(self) -> usize {
        self.to as usize
    }

    /// How far it moves, in semitones: positive upward, zero for a
    /// common tone.
    #[must_use]
    pub const fn semitones(self) -> i32 {
        self.semitones as i32
    }
}

/// How the voices of one voicing move to those of another: the result
/// of [`Voicing::leading_to`].
///
/// It states which voice goes where, and the distance is the sum of
/// those movements. It has a fixed size and is `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceLeading {
    movements: [Movement; MAX_MOVEMENTS],
    len: u8,
}

impl VoiceLeading {
    /// The movements, from the lowest voices to the highest.
    #[must_use]
    pub fn movements(&self) -> &[Movement] {
        &self.movements[..usize::from(self.len)]
    }

    /// The total movement: the sum of the semitones each voice moves,
    /// up or down.
    #[must_use]
    pub fn distance(&self) -> u32 {
        self.movements()
            .iter()
            .map(|movement| movement.semitones().unsigned_abs())
            .sum()
    }

    /// The largest movement of a single voice, in semitones.
    #[must_use]
    pub fn largest(&self) -> u32 {
        self.movements()
            .iter()
            .map(|movement| movement.semitones().unsigned_abs())
            .max()
            .unwrap_or(0)
    }

    /// How many voices keep their pitch.
    #[must_use]
    pub fn common_tones(&self) -> usize {
        self.movements()
            .iter()
            .filter(|movement| movement.semitones() == 0)
            .count()
    }
}

impl Voicing {
    /// The smallest movement that takes this voicing to `to`.
    ///
    /// With the same number of voices on both sides, each voice goes to
    /// the voice in the same position: the lowest to the lowest, and so
    /// on up. No other pairing of the voices moves less.
    ///
    /// With different numbers, voices split or merge: every voice on
    /// each side is paired with at least one on the other, the pairs do
    /// not cross, and the pairing is the one that moves least. Where several
    /// pairings move equally, the choice is made from the bottom: one
    /// voice to one voice if that can be, otherwise two voices merging
    /// before one voice splitting.
    ///
    /// Distances are in semitones of twelve-tone equal temperament:
    /// enharmonic pitches are no distance apart.
    ///
    /// ```
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let g7: Voicing = "B3 D4 F4 G4".parse()?;
    /// let c: Voicing = "C4 E4 G4".parse()?;
    /// let leading = g7.leading_to(&c);
    ///
    /// // B to C, D and F both to E, and G stays.
    /// let pairs: Vec<_> = leading
    ///     .movements()
    ///     .iter()
    ///     .map(|movement| (movement.from(), movement.to(), movement.semitones()))
    ///     .collect();
    /// assert_eq!(pairs, [(0, 0, 1), (1, 1, 2), (2, 1, -1), (3, 2, 0)]);
    /// assert_eq!(leading.distance(), 4);
    /// assert_eq!(leading.largest(), 2);
    /// assert_eq!(leading.common_tones(), 1);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    // Voice indices and counts are below `2 * MAX_VOICES`, and two
    // pitches are at most 255 octaves apart, which fits sixteen bits.
    #[allow(clippy::cast_possible_truncation)]
    pub fn leading_to(&self, to: &Self) -> VoiceLeading {
        let from = self.pitches();
        let to = to.pitches();
        let step = |i: usize, j: usize| to[j].semitones_from_c0() - from[i].semitones_from_c0();
        let mut movements = [Movement {
            from: 0,
            to: 0,
            semitones: 0,
        }; MAX_MOVEMENTS];
        let movement = |i: usize, j: usize| Movement {
            from: i as u8,
            to: j as u8,
            semitones: step(i, j) as i16,
        };

        if from.len() == to.len() {
            for (index, slot) in movements.iter_mut().enumerate().take(from.len()) {
                *slot = movement(index, index);
            }
            return VoiceLeading {
                movements,
                len: from.len() as u8,
            };
        }

        // cost[i][j]: the least movement that pairs the voices from
        // `i` and `j` upward.
        let mut cost = [[0_u32; Voicing::MAX_VOICES]; Voicing::MAX_VOICES];
        for i in (0..from.len()).rev() {
            for j in (0..to.len()).rev() {
                let rest = match (i + 1 < from.len(), j + 1 < to.len()) {
                    (false, false) => 0,
                    (true, false) => cost[i + 1][j],
                    (false, true) => cost[i][j + 1],
                    (true, true) => cost[i + 1][j + 1].min(cost[i + 1][j]).min(cost[i][j + 1]),
                };
                cost[i][j] = step(i, j).unsigned_abs() + rest;
            }
        }
        let (mut i, mut j, mut len) = (0, 0, 0);
        loop {
            movements[len] = movement(i, j);
            len += 1;
            let rest = cost[i][j] - step(i, j).unsigned_abs();
            let (up_from, up_to) = (i + 1 < from.len(), j + 1 < to.len());
            if up_from && up_to && cost[i + 1][j + 1] == rest {
                i += 1;
                j += 1;
            } else if up_from && cost[i + 1][j] == rest {
                i += 1;
            } else if up_to {
                j += 1;
            } else {
                break;
            }
        }
        VoiceLeading {
            movements,
            len: len as u8,
        }
    }
}

/// A motion between two voices that some styles avoid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FindingKind {
    /// Two voices a perfect fifth apart, or a fifth and octaves, move
    /// in the same direction to another perfect fifth.
    ParallelFifths,
    /// Two voices one or more octaves apart move in the same direction
    /// to another octave.
    ParallelOctaves,
    /// Two voices on the same pitch move together to another pitch.
    ParallelUnisons,
    /// A voice moves past where its neighbour was: the lower voice above
    /// the upper one's previous pitch, or the upper voice below the
    /// lower one's.
    Overlap,
}

/// One result of [`check`]: a motion and the two voices that make it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Finding {
    /// What was found.
    pub kind: FindingKind,
    /// The lower of the two voices, counted from the bottom, from 0.
    pub lower: usize,
    /// The upper of the two voices.
    pub upper: usize,
}

/// What two voices are apart, as far as [`check`] is concerned.
#[derive(PartialEq, Eq, Clone, Copy)]
enum Perfect {
    Unison,
    Octave,
    Fifth,
    Other,
}

fn perfect(voicing: &Voicing, lower: usize, upper: usize) -> Perfect {
    let (low, high) = (voicing.pitches()[lower], voicing.pitches()[upper]);
    let semitones = high.semitones_from_c0() - low.semitones_from_c0();
    let steps = high.diatonic_position() - low.diatonic_position();
    match (steps.rem_euclid(7), semitones.rem_euclid(12)) {
        (0, 0) if semitones == 0 => Perfect::Unison,
        (0, 0) => Perfect::Octave,
        (4, 7) => Perfect::Fifth,
        _ => Perfect::Other,
    }
}

/// The parallel perfect intervals and the overlaps in the movement from
/// one voicing to the next, each voice going to the voice in the same
/// position.
///
/// Returns `None` if the voicings have different numbers of voices.
/// Findings come in order of the lower voice, then the upper, with the
/// parallel motion of a pair before its overlap.
///
/// Whether a finding is a fault is a matter of style, and the caller's
/// decision. Intervals are judged as written: a diminished sixth is not
/// a fifth. Fifths or octaves reached by contrary motion are not
/// reported, and neither is similar motion into a perfect interval from
/// another interval.
///
/// ```
/// use music_theory_core::voicing::{check, Finding, FindingKind, Voicing};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let c: Voicing = "C3 G3 E4 C5".parse()?;
/// let d: Voicing = "D3 A3 F4 D5".parse()?;
/// let findings = check(&c, &d).ok_or(music_theory_core::Error::InvalidVoicing)?;
/// assert_eq!(
///     findings,
///     [
///         Finding { kind: FindingKind::ParallelFifths, lower: 0, upper: 1 },
///         Finding { kind: FindingKind::ParallelOctaves, lower: 0, upper: 3 },
///     ]
/// );
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn check(from: &Voicing, to: &Voicing) -> Option<Vec<Finding>> {
    if from.len() != to.len() {
        return None;
    }
    let sounding = |voicing: &Voicing, voice: usize| voicing.pitches()[voice].semitones_from_c0();
    let step = |voice: usize| sounding(to, voice) - sounding(from, voice);
    let mut findings = Vec::new();
    for lower in 0..from.len() {
        for upper in lower + 1..from.len() {
            let together = step(lower) != 0 && step(lower).signum() == step(upper).signum();
            let before = perfect(from, lower, upper);
            if together && before != Perfect::Other && before == perfect(to, lower, upper) {
                let kind = match before {
                    Perfect::Fifth => FindingKind::ParallelFifths,
                    Perfect::Octave => FindingKind::ParallelOctaves,
                    _ => FindingKind::ParallelUnisons,
                };
                findings.push(Finding { kind, lower, upper });
            }
            let overlaps = sounding(to, lower) > sounding(from, upper)
                || sounding(to, upper) < sounding(from, lower);
            if upper == lower + 1 && overlaps {
                findings.push(Finding {
                    kind: FindingKind::Overlap,
                    lower,
                    upper,
                });
            }
        }
    }
    Some(findings)
}
