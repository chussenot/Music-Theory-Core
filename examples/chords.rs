//! Chords: reading symbols, chord tones, inversions, transposition, and
//! naming the chord a set of notes makes.
//!
//! Run with `cargo run --example chords`.

use music_theory_core::chord::{identify, Chord};
use music_theory_core::{Error, Interval, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    println!("Chord tones, spelled by the chord:");
    for symbol in ["C", "Em7", "F#m7b5", "Bbmaj9", "Cdim7", "E7#9", "Ab13"] {
        let chord: Chord = symbol.parse()?;
        let tones: Vec<String> = chord.tones().map(|tone| tone.to_string()).collect();
        println!("  {symbol:<8} {}", tones.join(" "));
    }

    println!("\nA ii-V-I in C, moved to every key a fourth apart:");
    let mut progression: Vec<Chord> = ["Dm7", "G7", "Cmaj7"]
        .iter()
        .map(|symbol| symbol.parse())
        .collect::<Result<_, _>>()?;
    for _ in 0..4 {
        let symbols: Vec<String> = progression
            .iter()
            .map(|chord| format!("{chord:#}"))
            .collect();
        println!("  {}", symbols.join("  "));
        for chord in &mut progression {
            *chord = chord.transpose(Interval::PERFECT_FOURTH)?;
        }
    }

    println!("\nInversions of G7:");
    let seventh: Chord = "G7".parse()?;
    for number in 0..seventh.len() {
        if let Some(inversion) = seventh.inversion(number) {
            println!("  {number}: {inversion}");
        }
    }

    println!("\nThe same four notes over different bass notes:");
    let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::G, NoteName::A]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    for bass in [NoteName::C, NoteName::A, NoteName::E] {
        let readings: Vec<String> = identify(notes, Some(bass.pitch_class()))
            .into_iter()
            .map(|candidate| {
                candidate
                    .chord(SpellingPreference::Flats)
                    .map(|c| c.to_string())
            })
            .collect::<Result<_, _>>()?;
        println!("  over {bass}: {}", readings.join(", "));
    }
    Ok(())
}
