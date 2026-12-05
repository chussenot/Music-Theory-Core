//! Keys: signatures, related keys, and naming MIDI notes as a key names
//! them.
//!
//! Run with `cargo run --example keys`.

use music_theory_core::key::Key;
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    println!("The thirty keys in common use:");
    for key in Key::CONVENTIONAL {
        let altered: Vec<String> = key
            .signature()
            .altered()
            .map(|note| note.to_string())
            .collect();
        println!(
            "  {key:<9} {:<18} {}",
            key.signature().to_string(),
            altered.join(" ")
        );
    }

    let key: Key = "A major".parse()?;
    println!("\nAround {key}:");
    println!("  relative     {}", key.relative()?);
    println!("  parallel     {}", key.parallel()?);
    println!("  dominant     {}", key.dominant()?);
    println!("  subdominant  {}", key.subdominant()?);
    let far: Key = "Eb major".parse()?;
    println!(
        "  {far} is {} steps round the circle of fifths",
        key.circle_distance(far)
    );

    println!("\nA key without a printed signature, and the one to use instead:");
    let theoretical: Key = "G# major".parse()?;
    println!(
        "  {theoretical} has {}; {} has {}",
        theoretical.signature(),
        theoretical.simplest_enharmonic()?,
        theoretical.simplest_enharmonic()?.signature()
    );

    println!("\nThe same five black keys, named by four keys:");
    let black_keys = [61, 63, 66, 68, 70];
    for key in ["E major", "Ab major", "A minor", "C minor"] {
        let key: Key = key.parse()?;
        let mut names = Vec::new();
        for number in black_keys {
            let pitch = MidiNote::new(number)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
            names.push(format!("{:<4}", key.spell_pitch(pitch)?.to_string()));
        }
        println!("  {key:<9} {}", names.join(" "));
    }
    Ok(())
}
