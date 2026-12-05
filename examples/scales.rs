//! Scales: notes on any tonic, modes, walking a scale across octaves,
//! and naming the scales a set of notes belongs to.
//!
//! Run with `cargo run --example scales`.

use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::scale::{identify, Scale, ScalePattern};
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    println!("One pattern, any tonic, always one letter per note:");
    for tonic in ["C", "A", "F#", "Db"] {
        let scale = Scale::new(tonic.parse()?, ScalePattern::MAJOR)?;
        let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
        println!("  {scale:<10} {}", notes.join(" "));
    }

    println!("\nThe modes of C major:");
    let c_major = Scale::new(NoteName::C, ScalePattern::MAJOR)?;
    for degree in 1..=c_major.len() {
        if let Some(mode) = c_major.mode(degree) {
            let notes: Vec<String> = mode.notes().map(|note| note.to_string()).collect();
            println!("  {degree}: {mode:<16} {}", notes.join(" "));
        }
    }

    println!("\nSixteen pads on A minor pentatonic, from A2, as MIDI notes:");
    let pads = Scale::new(NoteName::A, ScalePattern::MINOR_PENTATONIC)?;
    for row in 0..4 {
        let mut line = String::new();
        for column in 0..4 {
            let pitch = pads.pitch_at(2, row * 4 + column)?;
            let note = MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4)?;
            line.push_str(&format!("{pitch:>4} ({:>2})  ", note.number()));
        }
        println!("  {line}");
    }

    println!("\nWhich scales hold the notes D F A C#?");
    let notes: PitchClassSet = ["D", "F", "A", "C#"]
        .iter()
        .map(|name| name.parse::<NoteName>().map(|name| name.pitch_class()))
        .collect::<Result<_, _>>()?;
    for candidate in identify(notes).into_iter().take(5) {
        let scale = candidate.scale(SpellingPreference::Flats)?;
        println!("  {scale:<24} ({} of its notes unused)", candidate.unused);
    }
    Ok(())
}
