//! How `StorageBar` divides its track, which Slint has no loop for.

/// Between the segments of the track, in pixels.
const GAP: f32 = 2.0;
/// The least width of a segment, so that a small value still shows.
const LEAST: f32 = 4.0;

/// The left edge and the width of each segment in a track `width` wide, in
/// proportion to its value. A value that is not above 0 gets no width.
#[must_use]
pub fn segments(values: &[f32], width: f32) -> Vec<(f32, f32)> {
    let shown = values.iter().filter(|value| **value > 0.0).count();
    let mut widths = vec![None; values.len()];
    let mut free = width - GAP * shown.saturating_sub(1) as f32;
    // Like a flex box: whoever would get less than the least takes that, and
    // the others share what is left.
    let unit = loop {
        let open = |i: &usize| values[*i] > 0.0 && widths[*i].is_none();
        let total = (0..values.len())
            .filter(open)
            .map(|i| values[i])
            .sum::<f32>();
        let unit = if total > 0.0 {
            free.max(0.0) / total
        } else {
            0.0
        };
        let narrow = (0..values.len())
            .filter(open)
            .filter(|&i| values[i] * unit < LEAST)
            .collect::<Vec<_>>();
        if narrow.is_empty() {
            break unit;
        }
        for i in narrow {
            widths[i] = Some(LEAST);
            free -= LEAST;
        }
    };
    let mut x = 0.0;
    values
        .iter()
        .zip(widths)
        .map(|(&value, width)| {
            if value <= 0.0 || value.is_nan() {
                return (x, 0.0);
            }
            let segment = (x, width.unwrap_or(value * unit));
            x += segment.1 + GAP;
            segment
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::segments;

    #[test]
    fn they_share_the_track_by_value() {
        assert_eq!(segments(&[1.0, 3.0], 102.0), [(0.0, 25.0), (27.0, 75.0)]);
        assert_eq!(segments(&[], 100.0), []);
        assert_eq!(segments(&[5.0], 100.0), [(0.0, 100.0)]);
    }

    #[test]
    fn nothing_has_no_segment_and_little_still_shows() {
        let track = segments(&[0.0, 0.001, f32::NAN, 1.0, 1.0], 108.0);
        assert_eq!(track[0].1, 0.0);
        assert_eq!(track[1], (0.0, 4.0));
        assert_eq!(track[2].1, 0.0);
        assert_eq!(track[3], (6.0, 50.0));
        assert_eq!(track[4], (58.0, 50.0));
    }
}
