//! The patterned ripple of Android 12 and later (AOSP `RippleShader`): a soft
//! wave that drifts from the pressed point to the center of the surface, with
//! a ring of sparkles that fades out before the press settles.
//!
//! The software renderer has no shaders, so the shader runs here, over the
//! pixels of the pressed surface. `ui/ripple.slint` drives the timeline.

use std::f64::consts::PI;

use slint::{Color, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

/// Sparkle cell edge in physical pixels (AOSP `RippleShader` density scale).
const NOISE_CELL_SIZE: f32 = 2.1;
/// AOSP scales the radius of the surface's circumcircle by this.
const MAX_RADIUS_SCALE: f32 = 2.3;
/// AOSP advances the noise phase by 7000 / 214 units over 7 seconds.
const NOISE_PHASE_RATE: f64 = 32.0 / 7000.0;
const ENTER_MILLIS: f64 = 450.0;

/// One frame of a ripple. Lengths are physical pixels from the top left
/// corner of the surface.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub width: f32,
    pub height: f32,
    /// Clockwise from the top left.
    pub corner_radii: [f32; 4],
    pub touch_x: f32,
    pub touch_y: f32,
    /// How much of the enter time has passed, up to 1.
    pub entered: f32,
    /// How much of the exit time has passed, up to 1.
    pub exited: f32,
    /// Gives a press its own sparkles: the time it started, in milliseconds.
    pub seed: f32,
    /// The color of the content on the surface.
    pub tint: Color,
    /// Whether the wave drifts to the center of the surface.
    pub centers: bool,
    /// How strong the wave and the sparkles are.
    pub opacity: f32,
    pub sparkle_opacity: f32,
    /// Scales how far the wave reaches.
    pub radius_scale: f32,
}

/// Draws `frame`, clipped to the rounded corners of its surface, because the
/// software renderer only clips to rectangles.
#[must_use]
pub fn render(frame: &Frame) -> Image {
    Image::from_rgba8_premultiplied(pixels(frame))
}

/// Adds `wave` to the running `waves` in place, so that those keep their
/// animations. The empty model a `Ripple` starts with cannot grow, and a new
/// one takes its place. Generic, because every UI generates its own type.
#[doc(hidden)]
#[must_use]
pub fn add_wave<T: Clone + 'static>(waves: ModelRc<T>, wave: T) -> ModelRc<T> {
    if let Some(model) = waves.as_any().downcast_ref::<VecModel<T>>() {
        model.push(wave);
        return waves;
    }
    ModelRc::new(VecModel::from(vec![wave]))
}

/// Removes the wave that `is_ended` finds.
#[doc(hidden)]
pub fn remove_wave<T: Clone + 'static>(waves: &ModelRc<T>, is_ended: impl FnMut(T) -> bool) {
    if let Some(model) = waves.as_any().downcast_ref::<VecModel<T>>()
        && let Some(index) = model.iter().position(is_ended)
    {
        model.remove(index);
    }
}

fn pixels(frame: &Frame) -> SharedPixelBuffer<Rgba8Pixel> {
    let (columns, rows) = (
        frame.width.round().max(1.0) as u32,
        frame.height.round().max(1.0) as u32,
    );
    let (width, height) = (columns as f32, rows as f32);
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(columns, rows);

    let progress = fast_out_slow_in(frame.entered) * 0.5 + frame.exited.clamp(0.0, 1.0) * 0.5;
    let tint = frame.tint.to_argb_f32();
    // Dark content means a light surface, where only dark sparkles are visible.
    let on_light_surface = 0.2126 * tint.red + 0.7152 * tint.green + 0.0722 * tint.blue < 0.5;

    let fade_in = sub_progress(0.0, 0.13, progress);
    let fade_out = {
        let linear = 1.0 - sub_progress(0.4, 1.0, progress);
        // A dark tint on a light surface has about half the contrast of the
        // opposite, so its tail would vanish early without easing.
        if on_light_surface {
            linear * (2.0 - linear)
        } else {
            linear
        }
    };
    let wave_alpha = fade_in.min(fade_out) * frame.opacity * tint.alpha;
    let sparkle_fade = fade_in.min(1.0 - sub_progress(0.4, 0.5, progress));

    let to_center = if frame.centers {
        (progress * 2.0).min(1.0)
    } else {
        0.0
    };
    let center = (
        mix(frame.touch_x, width / 2.0, to_center),
        mix(frame.touch_y, height / 2.0, to_center),
    );
    let max_radius = length(width, height) / 2.0 * MAX_RADIUS_SCALE * frame.radius_scale;
    let radius = max_radius * progress;
    let ring = 0.05 * max_radius;
    let noise = Noise::new(
        f64::from(frame.seed) + f64::from(frame.entered) * ENTER_MILLIS * NOISE_PHASE_RATE,
    );
    let sparkle_color = if on_light_surface {
        0.0
    } else {
        frame.sparkle_opacity
    };
    let mask = CornerMask::new(width, height, frame.corner_radii);

    // Which cells of the current row of cells sparkle.
    let mut cells = vec![false; (width / NOISE_CELL_SIZE) as usize + 1];
    let mut cell_row = None;

    for (row, line) in buffer
        .make_mut_slice()
        .chunks_exact_mut(columns as usize)
        .enumerate()
    {
        let y = row as f32 + 0.5;
        if sparkle_fade > 0.0 {
            let current = (y / NOISE_CELL_SIZE) as usize;
            if cell_row != Some(current) {
                cell_row = Some(current);
                let v = current as f32 * NOISE_CELL_SIZE / height;
                for (column, cell) in cells.iter_mut().enumerate() {
                    *cell = noise.sparkles(column as f32 * NOISE_CELL_SIZE / width, v);
                }
            }
        }
        for (column, pixel) in line.iter_mut().enumerate() {
            let x = column as f32 + 0.5;
            let distance = length(x - center.0, y - center.1);
            let wave = soft_circle(distance, radius, 1.0) * wave_alpha;
            let sparkle = if sparkle_fade > 0.0 && cells[(x / NOISE_CELL_SIZE) as usize] {
                let ring = soft_circle(distance, radius + ring, 1.0)
                    - soft_circle(distance, (radius - ring).max(0.0), 1.0);
                ring.clamp(0.0, 1.0)
                    * sparkle_fade
                    * frame.sparkle_opacity
                    * noise.turbulence(x / width, y / height)
            } else {
                0.0
            };
            let coverage = mask.coverage(x, y) * 255.0;
            let channel =
                |tint: f32| (mix(tint * wave, sparkle_color, sparkle) * coverage + 0.5) as u8;
            *pixel = Rgba8Pixel {
                r: channel(tint.red),
                g: channel(tint.green),
                b: channel(tint.blue),
                a: (mix(wave, frame.sparkle_opacity, sparkle) * coverage + 0.5) as u8,
            };
        }
    }
    buffer
}

/// The noise of one frame.
struct Noise {
    /// `sin(PI * (phase + 0.35 * i))` of the four sparkle bands.
    bands: [f32; 4],
    grids: [Grid; 3],
}

impl Noise {
    fn new(phase: f64) -> Self {
        const SCALE: f64 = 1.5;
        const ROTATE_STEP: f64 = PI * 0.007_812_5;
        let grid = |diameter: f32, offset: f64, speed: f64, drift: f64, step: f64, turn: f64| {
            let (drift_sin, drift_cos) = (SCALE * drift).sin_cos();
            let (sin, cos) = (phase * step + turn * PI).sin_cos();
            Grid {
                diameter,
                center: (
                    (SCALE * offset + phase * speed * drift_cos) as f32,
                    (SCALE * offset + phase * speed * drift_sin) as f32,
                ),
                sin: sin as f32,
                cos: cos as f32,
            }
        };
        Self {
            bands: [0.0, 1.0, 2.0, 3.0]
                .map(|band: f64| (PI * (phase * 0.001 + 0.35 * band)).sin() as f32),
            grids: [
                grid(0.17, 0.5, 0.01, 0.55, ROTATE_STEP, 1.7),
                grid(0.2, 0.2, -0.0066, 0.45, -ROTATE_STEP, 2.0),
                grid(0.275, 1.0, -0.0066, 0.35, ROTATE_STEP, 2.75),
            ],
        }
    }

    /// Whether the cell at `(u, v)`, fractions of the surface, sparkles.
    fn sparkles(&self, u: f32, v: f32) -> bool {
        let noise = triangle_noise(u, v);
        self.bands.iter().enumerate().any(|(band, offset)| {
            let low = band as f32 * 0.1;
            (low..low + 0.05).contains(&(noise + offset))
        })
    }

    /// How dense the sparkles are around `(u, v)`.
    fn turbulence(&self, u: f32, v: f32) -> f32 {
        let [first, second, third] = self
            .grids
            .each_ref()
            .map(|grid| grid.at(u * Grid::SCALE, v * Grid::SCALE));
        (0.45 + 0.8 * (first * first + second - third) * 0.5).clamp(0.0, 1.0)
    }
}

/// A turning, drifting grid of soft circles.
struct Grid {
    diameter: f32,
    center: (f32, f32),
    sin: f32,
    cos: f32,
}

impl Grid {
    const SCALE: f32 = 0.8;

    fn at(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (self.center.0 - x, self.center.1 - y);
        let x = self.cos * dx + self.sin * dy + self.center.0;
        let y = self.cos * dy - self.sin * dx + self.center.1;
        let cell_center = self.diameter / Self::SCALE * 0.5;
        let radius = 0.65 * cell_center;
        let distance = length(
            x.rem_euclid(self.diameter) / Self::SCALE - cell_center,
            y.rem_euclid(self.diameter) / Self::SCALE - cell_center,
        );
        soft_circle(distance, radius, radius * 50.0)
    }
}

/// How much of a pixel lies inside a rounded rectangle.
struct CornerMask {
    half: (f32, f32),
    /// Clockwise from the top left.
    radii: [f32; 4],
}

impl CornerMask {
    fn new(width: f32, height: f32, radii: [f32; 4]) -> Self {
        let half = (width / 2.0, height / 2.0);
        Self {
            half,
            radii: radii.map(|radius| radius.clamp(0.0, half.0.min(half.1))),
        }
    }

    fn coverage(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.half.0, y - self.half.1);
        let [top_left, top_right, bottom_right, bottom_left] = self.radii;
        let radius = match (dx < 0.0, dy < 0.0) {
            (true, true) => top_left,
            (false, true) => top_right,
            (false, false) => bottom_right,
            (true, false) => bottom_left,
        };
        let dx = dx.abs() - (self.half.0 - radius);
        let dy = dy.abs() - (self.half.1 - radius);
        if dx <= 0.0 || dy <= 0.0 {
            return 1.0;
        }
        (radius - length(dx, dy) + 0.5).clamp(0.0, 1.0)
    }
}

fn triangle_noise(x: f32, y: f32) -> f32 {
    let (x, y) = ((x * 5.3987).fract(), (y * 5.4421).fract());
    let shift = y * (x + 21.5351) + x * (y + 14.3137);
    let product = (x + shift) * (y + shift);
    (product * 95.4307).fract() + (product * 75.04961).fract() - 1.0
}

/// 1 inside a circle, 0 outside, over an edge `blur` radii wide.
fn soft_circle(distance: f32, radius: f32, blur: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let t = ((distance / radius - 1.0) / blur + 0.5).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// `f32::hypot` guards against overflow, which costs too much per pixel.
fn length(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn sub_progress(start: f32, end: f32, progress: f32) -> f32 {
    (progress.clamp(start, end) - start) / (end - start)
}

fn mix(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

/// AOSP `FAST_OUT_SLOW_IN`, `cubic-bezier(0.4, 0, 0.2, 1)`.
fn fast_out_slow_in(time: f32) -> f32 {
    let bezier = |t: f32, first: f32, second: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * first + 3.0 * u * t * t * second + t * t * t
    };
    let time = time.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..16 {
        let middle = f32::midpoint(low, high);
        if bezier(middle, 0.4, 0.2) < time {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(f32::midpoint(low, high), 0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(entered: f32, exited: f32, tint: Color) -> Frame {
        Frame {
            width: 160.0,
            height: 80.0,
            corner_radii: [40.0; 4],
            touch_x: 20.0,
            touch_y: 40.0,
            entered,
            exited,
            seed: 1234.0,
            tint,
            centers: true,
            opacity: 0.2,
            sparkle_opacity: 141.0 / 255.0,
            radius_scale: 1.0,
        }
    }

    fn alpha_at(buffer: &SharedPixelBuffer<Rgba8Pixel>, x: u32, y: u32) -> u8 {
        buffer.as_slice()[(y * buffer.width() + x) as usize].a
    }

    #[test]
    fn it_starts_and_ends_invisible() {
        for (entered, exited) in [(0.0, 0.0), (1.0, 1.0)] {
            let pixels = pixels(&frame(entered, exited, Color::from_rgb_u8(255, 255, 255)));
            assert!(pixels.as_slice().iter().all(|pixel| pixel.a == 0));
        }
    }

    #[test]
    fn the_wave_spreads_from_the_touch_point_within_the_corners() {
        let pixels = pixels(&frame(0.3, 0.0, Color::from_rgb_u8(255, 255, 255)));
        assert!(alpha_at(&pixels, 20, 40) > 0);
        assert_eq!(alpha_at(&pixels, 158, 40), 0, "not there yet");
        assert_eq!(alpha_at(&pixels, 1, 1), 0, "outside of the corner");
    }

    #[test]
    fn each_corner_has_its_own_radius() {
        let pixels = pixels(&Frame {
            corner_radii: [40.0, 0.0, 0.0, 40.0],
            ..frame(1.0, 0.0, Color::from_rgb_u8(255, 255, 255))
        });
        assert_eq!(alpha_at(&pixels, 1, 1), 0);
        assert!(alpha_at(&pixels, 158, 1) > 0);
        assert!(alpha_at(&pixels, 158, 78) > 0);
        assert_eq!(alpha_at(&pixels, 1, 78), 0);
    }

    #[test]
    fn a_wave_that_does_not_center_stays_where_it_started() {
        let wave = |centers| {
            let pixels = pixels(&Frame {
                centers,
                radius_scale: 0.4,
                ..frame(0.8, 0.0, Color::from_rgb_u8(0, 0, 0))
            });
            (alpha_at(&pixels, 20, 40), alpha_at(&pixels, 150, 40))
        };
        let (centered, stayed) = (wave(true), wave(false));
        assert!(stayed.0 > centered.0 || stayed.1 < centered.1);
    }

    #[test]
    fn a_held_wave_has_no_sparkles() {
        let distinct = |entered: f32| {
            let mut alphas: Vec<_> = pixels(&frame(entered, 0.0, Color::from_rgb_u8(0, 0, 0)))
                .as_slice()
                .iter()
                .map(|pixel| pixel.a)
                .collect();
            alphas.sort_unstable();
            alphas.dedup();
            alphas.last().copied().unwrap()
        };
        let wave = (0.2_f32 * 255.0).round() as u8;
        assert!(distinct(0.5) > wave, "sparkles are stronger than the wave");
        assert!(distinct(1.0) <= wave);
    }

    #[test]
    fn colors_stay_premultiplied() {
        for tint in [
            Color::from_rgb_u8(255, 255, 255),
            Color::from_rgb_u8(40, 20, 30),
        ] {
            for entered in [0.2, 0.5, 0.8] {
                for pixel in pixels(&frame(entered, 0.0, tint)).as_slice() {
                    assert!(pixel.r <= pixel.a && pixel.g <= pixel.a && pixel.b <= pixel.a);
                }
            }
        }
    }
}
