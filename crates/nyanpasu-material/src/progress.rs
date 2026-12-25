//! The shape of the wavy `CircularProgress`.

use std::{f32::consts::TAU, fmt::Write as _};

const CENTER: f32 = 50.0;
const WAVES: f32 = 10.0;

/// The part of a wavy ring from `start` to `end`, in turns from the top, as
/// the commands of a path in a box of 100.
#[must_use]
pub fn wavy_ring(radius: f32, amplitude: f32, start: f32, end: f32, phase: f32) -> String {
    let span = (end - start).clamp(0.0, 1.0);
    if span <= 0.0 {
        return String::new();
    }
    let steps = (span * 180.0).ceil().max(24.0) as u16;
    let mut path = String::with_capacity(usize::from(steps) * 14);
    for step in 0..=steps {
        let turn = start + span * f32::from(step) / f32::from(steps);
        let angle = (turn - 0.25) * TAU;
        let distance = radius + amplitude * (WAVES * angle + phase).sin();
        let command = if step == 0 { 'M' } else { 'L' };
        let x = CENTER + distance * angle.cos();
        let y = CENTER + distance * angle.sin();
        write!(path, "{command}{x:.2} {y:.2}").expect("writing to a string works");
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_at_the_top_and_goes_clockwise() {
        assert_eq!(wavy_ring(40.0, 0.0, 0.0, 0.0, 0.0), "");
        let quarter = wavy_ring(40.0, 0.0, 0.0, 0.25, 0.0);
        assert!(quarter.starts_with("M50.00 10.00L"), "{quarter}");
        assert!(quarter.ends_with("L90.00 50.00"), "{quarter}");
        assert_eq!(
            wavy_ring(40.0, 3.0, 0.0, 1.0, 0.0).matches('L').count(),
            180
        );
    }
}
