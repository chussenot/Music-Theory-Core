//! Calculating intervals: between pitches, by name, inverted and stacked.
//!
//! ```sh
//! cargo run --example intervals
//! ```

use music_theory_core::{Error, Interval, IntervalQuality, SpelledPitch};

fn main() -> Result<(), Error> {
    // The interval between two written pitches follows their spelling.
    println!("Between pitches:");
    for (from, to) in [
        ("C4", "E4"),
        ("C4", "Eb4"),
        ("C4", "D#4"),
        ("C4", "F#4"),
        ("C4", "Gb4"),
        ("E4", "C4"),
        ("C4", "D5"),
    ] {
        let (from, to): (SpelledPitch, SpelledPitch) = (from.parse()?, to.parse()?);
        let interval = Interval::between(from, to);
        println!(
            "  {from:>3} to {to:<3}  {interval:>4}  {} steps, {:>2} semitones, {:?}",
            interval.steps(),
            interval.semitones(),
            interval.direction()
        );
    }

    // The tritone has two spellings that are different intervals.
    let (augmented, diminished) = (Interval::AUGMENTED_FOURTH, Interval::DIMINISHED_FIFTH);
    println!(
        "\n{augmented} == {diminished}: {}; enharmonic: {}; both tritones: {}",
        augmented == diminished,
        augmented.is_enharmonic_with(diminished),
        augmented.is_tritone() && diminished.is_tritone()
    );

    // Built from a quality and a number, or parsed.
    let minor_seventh = Interval::new(IntervalQuality::Minor, 7)?;
    assert_eq!(minor_seventh, "m7".parse()?);
    assert!(Interval::new(IntervalQuality::Perfect, 3).is_err());
    println!("\nThere is no perfect third: Interval::new refuses it.");

    println!("\nInversions and classes:");
    for name in ["m2", "M3", "P4", "A4", "m7", "M9", "P11"] {
        let interval: Interval = name.parse()?;
        println!(
            "  {interval:>3} inverts to {:>2}; simple form {:>2}; class {}; {:?}",
            interval.invert(),
            interval.simple(),
            interval.interval_class(),
            interval.consonance()
        );
    }

    // Stacking thirds spells the chords; the library has no chord type
    // yet, and intervals are enough to show what one will be made of.
    println!("\nStacked thirds from C4:");
    let root: SpelledPitch = "C4".parse()?;
    for (label, thirds) in [
        (
            "major triad",
            [Interval::MAJOR_THIRD, Interval::MINOR_THIRD],
        ),
        (
            "minor triad",
            [Interval::MINOR_THIRD, Interval::MAJOR_THIRD],
        ),
        (
            "diminished ",
            [Interval::MINOR_THIRD, Interval::MINOR_THIRD],
        ),
        (
            "augmented  ",
            [Interval::MAJOR_THIRD, Interval::MAJOR_THIRD],
        ),
    ] {
        let third = root.transpose(thirds[0])?;
        let fifth = third.transpose(thirds[1])?;
        println!(
            "  {label}: {root} {third} {fifth}  (outer interval {})",
            thirds[0] + thirds[1]
        );
    }

    Ok(())
}
