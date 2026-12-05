//! Temperaments: the same notes in several tunings, and where G sharp
//! and A flat part company.
//!
//! Run with `cargo run --example temperaments`.

use music_theory_core::tuning::{
    Cents, Frequency, KeyboardTuning, RegularTuning, SpelledTuning, Tuning,
    TwelveToneEqualTemperament,
};
use music_theory_core::{Error, PitchClassSet, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let a4 = Frequency::A440;
    let tunings = [
        ("equal", KeyboardTuning::equal(a4)),
        ("Pythagorean", KeyboardTuning::pythagorean(a4)),
        (
            "1/4-comma meantone",
            KeyboardTuning::quarter_comma_meantone(a4),
        ),
        ("Werckmeister III", KeyboardTuning::werckmeister_iii(a4)),
        ("Vallotti", KeyboardTuning::vallotti(a4)),
        ("just, on C", KeyboardTuning::just(a4)),
    ];

    // How pure is the C major triad in each?
    let c: SpelledPitch = "C4".parse()?;
    let e: SpelledPitch = "E4".parse()?;
    let g: SpelledPitch = "G4".parse()?;
    println!(
        "{:<20} {:>10} {:>12} {:>12}",
        "tuning", "C4", "third", "fifth"
    );
    for (name, tuning) in tunings {
        let root = tuning.frequency(c.to_absolute());
        let third = root.cents_to(tuning.frequency(e.to_absolute())) - Cents::PURE_MAJOR_THIRD;
        let fifth = root.cents_to(tuning.frequency(g.to_absolute())) - Cents::PURE_FIFTH;
        println!("{name:<20} {root:>7.2} {third:>+6.1} {fifth:>+6.1}");
    }

    // What a synthesizer needs: the offset of each key from equal temperament.
    let vallotti = KeyboardTuning::vallotti(a4);
    println!("\nVallotti, cents from equal temperament:");
    for class in PitchClassSet::CHROMATIC.iter() {
        let name = class.spell(SpellingPreference::Sharps);
        println!(
            "  {:<2} {:+.2}",
            name.to_string(),
            vallotti.deviation(class).value()
        );
    }

    // A regular tuning hears the spelling.
    let meantone = RegularTuning::quarter_comma_meantone(a4);
    let equal = TwelveToneEqualTemperament::A440;
    println!("\nG#4 and Ab4:");
    for (name, tuning) in [
        ("equal", &equal as &dyn SpelledTuning),
        ("1/4-comma meantone", &meantone),
        ("Pythagorean", &RegularTuning::pythagorean(a4)),
    ] {
        let sharp = tuning.frequency_of("G#4".parse()?);
        let flat = tuning.frequency_of("Ab4".parse()?);
        println!(
            "  {name:<20} {sharp:.2}  {flat:.2}  apart by {:+.1}",
            sharp.cents_to(flat)
        );
    }
    Ok(())
}
