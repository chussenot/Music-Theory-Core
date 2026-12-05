//! Converting notes to MIDI note numbers and to frequencies, and back.
//!
//! ```sh
//! cargo run --example midi_and_frequency
//! ```

use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let scientific = OctaveConvention::MIDDLE_C4;
    let standard = TwelveToneEqualTemperament::A440;
    let baroque = TwelveToneEqualTemperament::new(Frequency::new(415.0)?);

    println!("pitch  MIDI     A4=440 Hz     A4=415 Hz");
    for name in ["A0", "C4", "C#4", "Db4", "A4", "C8"] {
        let pitch: SpelledPitch = name.parse()?;
        let note = MidiNote::from_pitch(pitch, scientific)?;
        println!(
            "{pitch:<5}  {note:>4}  {:>9.2}  {:>9.2}",
            standard.frequency(pitch.to_absolute()),
            baroque.frequency(pitch.to_absolute())
        );
    }

    // The same key under three labelling conventions.
    println!("\nMIDI note 60 is called:");
    for convention in [
        OctaveConvention::MIDDLE_C3,
        OctaveConvention::MIDDLE_C4,
        OctaveConvention::MIDDLE_C5,
    ] {
        let label = MidiNote::MIDDLE_C.to_spelled(convention, SpellingPreference::Sharps)?;
        println!(
            "  {label} where middle C is C{}",
            convention.middle_c_octave()
        );
    }

    // A black key has no spelling until the caller chooses one.
    let black_key = MidiNote::new(70)?;
    println!(
        "\nMIDI note {black_key} is {} or {}",
        black_key.to_spelled(scientific, SpellingPreference::Sharps)?,
        black_key.to_spelled(scientific, SpellingPreference::Flats)?
    );

    // From a measured frequency back to a note, its deviation, and the
    // pitch bend that reproduces the deviation on a MIDI instrument.
    println!("\nMeasured frequencies:");
    for hertz in [440.0, 446.0, 261.0, 50.0] {
        let frequency = Frequency::new(hertz)?;
        let (nearest, deviation) = standard.nearest_pitch(frequency)?;
        let note = MidiNote::from_pitch(nearest, scientific)?;
        let bend = PitchBend::from_cents(deviation, PitchBendRange::GENERAL_MIDI)?;
        println!(
            "  {frequency:>7.2} = {:<3} {deviation:>+6.1} = note {note:>2} with pitch bend {}",
            nearest.spell(SpellingPreference::Sharps)?,
            bend.value()
        );
    }

    Ok(())
}
