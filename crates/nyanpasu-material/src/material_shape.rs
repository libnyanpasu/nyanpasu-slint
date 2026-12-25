//! The outline of `MaterialShape`, which takes a loop.

use std::{f32::consts::TAU, fmt::Write as _};

/// Of the outline, as on the web.
const POINTS: u16 = 96;

/// The commands of a `Path` in a view box of 100: a circle with `petals`
/// waves that are `depth` deep, turned by `turn` turns. `squareness` is how far it
/// has become a square, from 0 to 1.
#[must_use]
pub fn outline(petals: f32, depth: f32, squareness: f32, turn: f32) -> String {
    let mut commands = String::new();
    let (turn_sin, turn_cos) = (turn * TAU).sin_cos();
    for index in 0..POINTS {
        let angle = f32::from(index) / f32::from(POINTS) * TAU;
        let (sin, cos) = angle.sin_cos();
        let cookie = 47.0 - depth * (1.0 - (petals * angle).cos()) / 2.0;
        let square = 50.0 / cos.abs().max(sin.abs());
        let radius = cookie + (square - cookie) * squareness;
        let (x, y) = (radius * cos, radius * sin);
        let _ = write!(
            commands,
            "{}{:.3} {:.3}",
            if index == 0 { 'M' } else { 'L' },
            50.0 + x * turn_cos - y * turn_sin,
            50.0 + x * turn_sin + y * turn_cos,
        );
    }
    commands.push('Z');
    commands
}

#[cfg(test)]
mod tests {
    use super::{POINTS, outline};

    /// How far every point is from the middle.
    fn radii(commands: &str) -> Vec<f32> {
        commands
            .trim_matches(['M', 'Z'])
            .split('L')
            .map(|point| {
                let (x, y) = point.split_once(' ').unwrap();
                (x.parse::<f32>().unwrap() - 50.0).hypot(y.parse::<f32>().unwrap() - 50.0)
            })
            .collect()
    }

    fn near(left: f32, right: f32) -> bool {
        (left - right).abs() < 0.01
    }

    #[test]
    fn petals_reach_from_the_edge_to_their_depth() {
        let radii = radii(&outline(6.0, 8.0, 0.0, 0.0));
        assert_eq!(radii.len(), usize::from(POINTS));
        // Six waves of 16 points each.
        for wave in radii.chunks(16) {
            assert!(near(wave[0], 47.0) && near(wave[8], 39.0), "{wave:?}");
        }
    }

    #[test]
    fn a_square_fills_the_box() {
        let radii = radii(&outline(6.0, 2.0, 1.0, 0.0));
        assert!(near(radii[0], 50.0), "{}", radii[0]);
        assert!(near(radii[12], 50.0 * 2_f32.sqrt()), "{}", radii[12]);
    }

    #[test]
    fn a_turn_by_one_petal_looks_the_same() {
        let still = radii(&outline(6.0, 8.0, 0.0, 0.0));
        let turned = outline(6.0, 8.0, 0.0, 1.0 / 6.0);
        // It starts at the next petal: 60° down from the right.
        assert!(turned.starts_with("M73.500 90.703L"), "{turned}");
        for (still, turned) in still.iter().zip(radii(&turned)) {
            assert!(near(*still, turned));
        }
    }
}
