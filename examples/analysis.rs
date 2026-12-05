//! Analysis: chords with tones left out, the key of a passage, and the
//! scales that go with a chord.
//!
//! Run with `cargo run --example analysis`.

use music_theory_core::chord::{identify_partial, Chord};
use music_theory_core::harmony::scales_for;
use music_theory_core::key::estimate;
use music_theory_core::{Error, NoteName, PitchClassSet, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    // A left hand plays C, E and B flat: a seventh chord without its fifth.
    let held = ["C", "E", "Bb"];
    let names = held
        .iter()
        .map(|name| name.parse::<NoteName>())
        .collect::<Result<Vec<_>, _>>()?;
    let notes: PitchClassSet = names.iter().map(|name| name.pitch_class()).collect();
    println!("{}:", held.join(" "));
    for found in identify_partial(notes, Some(names[0].pitch_class())) {
        let chord = found.chord.chord(SpellingPreference::Flats)?;
        let omitted: Vec<String> = found
            .omitted
            .iter()
            .map(|class| class.spell(SpellingPreference::Flats).to_string())
            .collect();
        println!("  {:<8} without {}", chord.to_string(), omitted.join(" "));
    }

    // The key of a melody, from how much of each note it has.
    let melody = "F#4 F#4 G4 A4 A4 G4 F#4 E4 D4 D4 E4 F#4 F#4 E4 E4";
    let mut weights = [0.0; 12];
    for note in melody.split_whitespace() {
        let pitch: SpelledPitch = note.parse()?;
        weights[usize::from(pitch.pitch_class().number())] += 1.0;
    }
    println!("\nThe melody fits:");
    for found in estimate(&weights).iter().take(4) {
        println!("  {:<10} {:+.3}", found.key.to_string(), found.correlation);
    }

    // What to play over a chord.
    for symbol in ["Dm7", "G7", "Cmaj7"] {
        let chord: Chord = symbol.parse()?;
        println!("\nScales for {chord}:");
        for found in scales_for(chord).iter().take(4) {
            let avoid: Vec<String> = found
                .scale
                .notes()
                .filter(|note| found.avoid.contains(note.pitch_class()))
                .map(|note| note.to_string())
                .collect();
            let name = found.scale.pattern().name().unwrap_or("unnamed");
            let avoid = if avoid.is_empty() {
                "none".to_owned()
            } else {
                avoid.join(" ")
            };
            println!("  {name:<18} avoid: {avoid}");
        }
    }
    Ok(())
}
