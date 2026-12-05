//! Harmony: the chords of a key, a progression in Roman numerals moved
//! from key to key, and chords explained by their place in a key.
//!
//! Run with `cargo run --example progressions`.

use music_theory_core::harmony::{analyze, borrowed_chords, diatonic_chord, identify};
use music_theory_core::key::Key;
use music_theory_core::progression::Progression;
use music_theory_core::{Error, NoteName, PitchClassSet};

fn main() -> Result<(), Error> {
    let key: Key = "D major".parse()?;

    println!("The seventh chords of {key}:");
    for degree in 1..=7 {
        let chord = diatonic_chord(key.scale(), degree, 4)?;
        let reading = analyze(chord, key)?[0];
        println!(
            "  {:<8} {:<8} {:?}",
            reading.numeral.to_string(),
            chord.to_string(),
            reading.function()
        );
    }

    println!("\nWhat {key} borrows from {}:", key.parallel()?);
    for reading in borrowed_chords(key, 3)? {
        println!("  {:<5} {}", reading.numeral.to_string(), reading.chord);
    }

    let progression: Progression = "Imaj7 V7/ii ii7 bII7 Imaj7".parse()?;
    println!("\nOne progression, three keys: {progression:#}");
    for key in ["C major", "F# major", "Ab major"] {
        let key: Key = key.parse()?;
        let chords: Vec<String> = progression
            .chords_in(key)?
            .iter()
            .map(|chord| format!("{chord:<7}"))
            .collect();
        println!("  {key:<9} {}", chords.join(" "));
    }

    let progression: Progression = "I IV V7 vi ii7 V7 I".parse()?;
    println!("\nCadences in {progression}:");
    for cadence in progression.cadences() {
        println!(
            "  {:?}, arriving on chord {}",
            cadence.kind,
            cadence.index + 1
        );
    }

    println!("\nChords explained in C major:");
    let key: Key = "C major".parse()?;
    for symbol in ["Dm7", "A7", "Fm", "F#dim7", "Db7", "Ab7", "F#7"] {
        let readings: Vec<String> = analyze(symbol.parse()?, key)?
            .iter()
            .map(|reading| format!("{} ({:?})", reading.numeral, reading.source))
            .collect();
        println!("  {symbol:<7} {}", readings.join(", "));
    }

    println!("\nThe keys G# B D F, read in two keys:");
    let notes: PitchClassSet = [NoteName::G_SHARP, NoteName::B, NoteName::D, NoteName::F]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    let bass = Some(NoteName::G_SHARP.pitch_class());
    for key in ["A minor", "C minor"] {
        let key: Key = key.parse()?;
        if let Some(reading) = identify(notes, bass, key)?.first() {
            println!(
                "  in {key:<9} {:<7} {}",
                reading.chord.to_string(),
                reading.numeral
            );
        }
    }
    Ok(())
}
