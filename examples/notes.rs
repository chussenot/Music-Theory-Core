//! Constructing notes, and transposing them without losing their spelling.
//!
//! ```sh
//! cargo run --example notes
//! ```

use music_theory_core::{
    Accidental, Error, Interval, NoteLetter, NoteName, SpelledPitch, SpellingPreference,
};

fn main() -> Result<(), Error> {
    // Three ways to the same pitch: parsed, built from parts, built from a
    // named constant.
    let parsed: SpelledPitch = "C#4".parse()?;
    let built = SpelledPitch::new(NoteLetter::C, Accidental::SHARP, 4);
    let named = NoteName::C_SHARP.in_octave(4);
    assert_eq!(parsed, built);
    assert_eq!(parsed, named);
    println!("{parsed} is {parsed:#} in Unicode");

    // C#4 and Db4 are different notes that sound alike.
    let d_flat: SpelledPitch = "Db4".parse()?;
    println!(
        "{parsed} == {d_flat}: {}; enharmonic: {}",
        parsed == d_flat,
        parsed.is_enharmonic_with(d_flat)
    );

    // Transposition keeps the spelling the interval implies.
    println!("\nA major third above:");
    for pitch in [parsed, d_flat] {
        println!("  {pitch} -> {}", pitch.transpose(Interval::MAJOR_THIRD)?);
    }

    // A melody, moved up a minor third, then down a perfect fourth.
    let melody: Vec<SpelledPitch> = ["E4", "F#4", "G4", "B4", "A4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    for interval in [Interval::MINOR_THIRD, -Interval::PERFECT_FOURTH] {
        let moved: Vec<String> = melody
            .iter()
            .map(|pitch| pitch.transpose(interval).map(|moved| moved.to_string()))
            .collect::<Result<_, _>>()?;
        println!("\nMelody by {interval:>3}: {}", moved.join(" "));
    }

    // Spelling an unspelled pitch is the caller's decision.
    let e_sharp = parsed.transpose(Interval::MAJOR_THIRD)?;
    println!(
        "\n{e_sharp} respelled simply: {}",
        e_sharp.respell(SpellingPreference::Sharps)?
    );
    let black_key = parsed.to_absolute();
    println!(
        "{} semitones above C0 is {} or {}",
        black_key.semitones_from_c0(),
        black_key.spell(SpellingPreference::Sharps)?,
        black_key.spell(SpellingPreference::Flats)?
    );

    // The circle of fifths, walked as a line: twelve fifths up from C do
    // not come back to C, they arrive at B#.
    let mut name = NoteName::C;
    let mut line = vec![name.to_string()];
    for _ in 0..12 {
        name = name.transpose(Interval::PERFECT_FIFTH)?;
        line.push(name.to_string());
    }
    println!("\nFifths from C: {}", line.join(" "));

    Ok(())
}
