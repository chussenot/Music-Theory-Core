//! Voicings: the standard positions of a chord, a search under
//! constraints, and a progression voiced with the least movement.
//!
//! Run with `cargo run --example voicings`.

use music_theory_core::chord::Chord;
use music_theory_core::progression::Progression;
use music_theory_core::voicing::{check, RootlessForm, Search, Voicing};
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    // The positions of one chord.
    let chord: Chord = "Dm9".parse()?;
    let close = Voicing::close(chord, 3)?;
    println!("{chord}");
    println!("  close      {close}");
    println!("  stacked    {}", Voicing::stacked(chord, 3)?);
    println!("  open       {}", Voicing::open(chord, 3)?);
    if let Some(rootless) = Voicing::rootless(chord, RootlessForm::A, 3)? {
        println!("  rootless A {rootless}");
        if let Some(drop2) = rootless.drop2() {
            println!("  its drop 2 {drop2}");
        }
    }
    if let Some(first) = close.rotate_up() {
        println!("  rotated up {first}");
    }

    // Every four-voice G7 between G2 and G4 with the fifth optional and
    // no more than a seventh between neighbours.
    let g7: Chord = "G7".parse()?;
    let search = Search::new(g7, 4, "G2".parse()?, "G4".parse()?)?
        .optional(Interval::PERFECT_FIFTH)
        .max_gap(10)
        .max_bass_gap(12);
    let found = search.voicings();
    println!("\n{g7}: {} voicings fit", found.items.len());
    for voicing in found.items.iter().take(5) {
        println!("  {voicing}   span {}", voicing.span());
    }

    // A progression in a key, each chord voiced as close to the last
    // as the range allows.
    let progression: Progression = "ii7 V7 Imaj7 vi7".parse()?;
    let chords = progression.chords_in("Bb major".parse()?)?;
    let mut current = Voicing::close(chords[0], 3)?;
    println!("\n{progression} in Bb major");
    println!("  {:<6} {current}", chords[0].to_string());
    for &next in &chords[1..] {
        let search = Search::new(next, 4, "G2".parse()?, "G4".parse()?)?.any_bass();
        let Some(&closest) = search.leading_from(&current).items.first() else {
            println!("  {next}: no voicing fits");
            continue;
        };
        let parallels = check(&current, &closest.voicing).map_or(0, |findings| findings.len());
        println!(
            "  {:<6} {}   moves {} semitones, {parallels} findings",
            next.to_string(),
            closest.voicing,
            closest.distance,
        );
        current = closest.voicing;
    }
    Ok(())
}
