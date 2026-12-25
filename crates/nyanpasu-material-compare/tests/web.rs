//! Holds each specimen against the pictures and measurements that
//! `compare/capture.mjs` took of the web interface. `docs/design.md` explains
//! the limits. The pictures of the last run, side by side, are in
//! `target/tmp/compare/index.html`.

use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs::{self, File},
    io::BufReader,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds, compare_file, ui};
use serde::{Deserialize, de::DeserializeOwned};
use slint::ComponentHandle as _;

/// Of the pictures, whose unit is the physical pixel.
const SCALE: f32 = 2.0;
/// How far an edge may be off, in physical pixels.
const EDGE: f32 = 1.0;
/// The same in a direction where the size comes from text.
const LOOSE_EDGE: f32 = 4.0;
/// How far a channel of a sample may be off.
const SAMPLE: u8 = 2;
/// From how much on a pixel counts as different.
const PIXEL: u8 = 16;
/// The share of a component's area that may differ,
const SHARE: f32 = 0.005;
/// and how many pixels of it in one piece.
const PIECE: usize = 12;
/// How far the ink of text may reach farther or less far, in physical pixels.
const INK_EDGE: usize = 4;
/// How far a channel of the color of text may be off.
const INK_COLOR: u8 = 6;
/// How much heavier or lighter text and small shapes may be.
const TEXT_INK: f32 = 0.15;
const SHAPE_INK: f32 = 0.1;

type Rect = [f32; 4];
type Point = [f32; 2];

fn all_states() -> Vec<String> {
    vec!["default".into()]
}

/// A specimen of `compare/specimens.json`. Lengths are logical, in the canvas.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Specimen {
    id: String,
    size: Point,
    /// What is behind the component, if not the canvas of a window.
    canvas: Option<String>,
    #[serde(default = "all_states")]
    states: Vec<String>,
    /// For what would never come to rest.
    #[serde(default, rename = "reduced-motion")]
    reduced_motion: bool,
    /// Takes the web as those see it who ask for more contrast: its glass is
    /// opaque then, as it always is here.
    #[serde(default, rename = "contrast")]
    _contrast: bool,
    /// The moment of an animation that repeats, in milliseconds.
    time: Option<u64>,
    /// The same for one that starts when the component appears.
    #[serde(rename = "since-shown")]
    since_shown: Option<u64>,
    /// Where the pointer goes, if not to the middle.
    pointer: Option<Point>,
    #[serde(rename = "root")]
    _root: String,
    /// The web's selector for each of the elements to find.
    #[serde(default)]
    parts: BTreeMap<String, String>,
    #[serde(default)]
    samples: BTreeMap<String, Point>,
    #[serde(default)]
    shapes: BTreeMap<String, Rect>,
    /// `width` or `height`, where text decides it.
    #[serde(default)]
    loose: Vec<String>,
    #[serde(default)]
    differences: Vec<Difference>,
}

/// Where the component differs on purpose, and by how much it may.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Difference {
    reason: String,
    #[serde(default)]
    states: Vec<String>,
    #[serde(default)]
    modes: Vec<String>,
    areas: Vec<Rect>,
    /// The share of the areas that may differ.
    share: f32,
}

#[derive(Deserialize)]
struct Measurements {
    specimens: BTreeMap<String, BTreeMap<String, Measured>>,
}

/// What the browser measured.
#[derive(Deserialize)]
struct Measured {
    root: Rect,
    parts: BTreeMap<String, Rect>,
    text: Vec<Rect>,
}

fn read_json<T: DeserializeOwned>(name: &str) -> T {
    let text = fs::read_to_string(compare_file(name)).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"))
}

type Rgb = [u8; 3];

fn distance(a: Rgb, b: Rgb) -> u8 {
    (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap()
}

/// An image of physical pixels.
#[derive(Clone)]
struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<Rgb>,
}

impl Picture {
    fn filled(width: usize, height: usize, color: Rgb) -> Self {
        Self {
            width,
            height,
            pixels: vec![color; width * height],
        }
    }

    fn read(path: &Path) -> Self {
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().unwrap();
        let mut data = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut data).unwrap();
        Self {
            width: info.width as usize,
            height: info.height as usize,
            pixels: data
                .chunks_exact(info.color_type.samples())
                .map(|pixel| [pixel[0], pixel[1], pixel[2]])
                .collect(),
        }
    }

    fn write(&self, path: &Path) {
        let file = File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(self.pixels.as_flattened())
            .unwrap();
    }

    fn at(&self, x: usize, y: usize) -> Rgb {
        self.pixels[y * self.width + x]
    }

    fn cut(&self, left: usize, top: usize, width: usize, height: usize) -> Self {
        let pixels = (top..top + height)
            .flat_map(|y| &self.pixels[y * self.width + left..][..width])
            .copied()
            .collect();
        Self {
            width,
            height,
            pixels,
        }
    }

    fn paste(&mut self, other: &Self, left: usize, top: usize) {
        for y in 0..other.height {
            self.pixels[(top + y) * self.width + left..][..other.width]
                .copy_from_slice(&other.pixels[y * other.width..][..other.width]);
        }
    }

    /// The pixels that `rect` touches after growing by `by`, both logical.
    fn inside(&self, [x, y, width, height]: Rect, by: f32) -> Vec<(usize, usize)> {
        let range = |from: f32, to: f32, end: usize| {
            let from = ((from - by) * SCALE).floor().max(0.0) as usize;
            from..(((to + by) * SCALE).ceil() as usize).min(end)
        };
        let columns = range(x, x + width, self.width);
        range(y, y + height, self.height)
            .flat_map(|y| columns.clone().map(move |x| (x, y)))
            .collect()
    }

    /// Whether each pixel is beside another color, where antialiasing differs.
    fn edges(&self) -> Vec<bool> {
        let mut edges = vec![false; self.pixels.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                    if nx < self.width
                        && ny < self.height
                        && distance(self.at(x, y), self.at(nx, ny)) > PIXEL
                    {
                        edges[y * self.width + x] = true;
                        edges[ny * self.width + nx] = true;
                    }
                }
            }
        }
        edges
    }

    /// The text or the small shape in `pixels`, on the color that most of
    /// them have.
    fn ink(&self, pixels: &[(usize, usize)]) -> Option<Ink> {
        let mut colors = BTreeMap::<Rgb, usize>::new();
        for &(x, y) in pixels {
            *colors.entry(self.at(x, y)).or_default() += 1;
        }
        let background = *colors.iter().max_by_key(|(_, count)| **count)?.0;
        let mut inked = pixels
            .iter()
            .filter(|&&(x, y)| distance(self.at(x, y), background) > 8)
            .copied()
            .collect::<Vec<_>>();
        let extent = [
            inked.iter().map(|p| p.0).min()?,
            inked.iter().map(|p| p.1).min()?,
            inked.iter().map(|p| p.0).max()?,
            inked.iter().map(|p| p.1).max()?,
        ];
        inked.sort_by_key(|&(x, y)| u8::MAX - distance(self.at(x, y), background));
        let strongest = &inked[..inked.len().div_ceil(10)];
        let color = std::array::from_fn(|channel| {
            let mut values = strongest
                .iter()
                .map(|&(x, y)| self.at(x, y)[channel])
                .collect::<Vec<_>>();
            values.sort_unstable();
            values[values.len() / 2]
        });
        let contrast = |pixel: Rgb| -> f32 {
            (0..3)
                .map(|i| f32::from(pixel[i].abs_diff(background[i])))
                .sum()
        };
        let amount = inked
            .iter()
            .map(|&(x, y)| contrast(self.at(x, y)))
            .sum::<f32>()
            / contrast(color);
        Some(Ink {
            extent,
            color,
            amount,
        })
    }
}

/// What a text or a small shape looks like, whatever its antialiasing.
struct Ink {
    /// Left, top, right and bottom, in physical pixels.
    extent: [usize; 4],
    color: Rgb,
    /// The area it covers, in physical pixels.
    amount: f32,
}

impl Ink {
    /// How much heavier than `other` it is, as a share.
    fn heavier_than(&self, other: &Self) -> f32 {
        self.amount / other.amount - 1.0
    }
}

/// How many pixels the largest connected piece of `marked` has.
fn largest_piece(marked: &[bool], width: usize) -> usize {
    let mut left = marked.to_vec();
    let mut largest = 0;
    for start in 0..left.len() {
        let mut stack = vec![start];
        let mut size = 0;
        while let Some(index) = stack.pop() {
            if !std::mem::take(&mut left[index]) {
                continue;
            }
            size += 1;
            let x = index % width;
            stack.extend((x > 0).then(|| index - 1));
            stack.extend((x + 1 < width).then(|| index + 1));
            stack.extend(index.checked_sub(width));
            stack.extend((index + width < left.len()).then(|| index + width));
        }
        largest = largest.max(size);
    }
    largest
}

/// Renders a specimen like the browser did, and measures it.
fn render(specimen: &Specimen, state: &str, mode: AppearanceMode) -> (Picture, Stage) {
    let size = (specimen.size[0], specimen.size[1]);
    let stage = Stage::new(&specimen.id, size, mode);
    if let Some(canvas) = &specimen.canvas {
        stage.window.set_canvas(canvas.into());
    }
    if specimen.reduced_motion {
        stage.window.global::<ui::Theme>().set_reduced_motion(true);
    }
    let [x, y] = specimen.pointer.unwrap_or([size.0 / 2.0, size.1 / 2.0]);
    match state {
        "default" => {}
        "hovered" => stage.move_to(x, y),
        "pressed" => stage.press(x, y),
        "focused" => stage.tab(),
        "disabled" => stage.window.set_enabled(false),
        _ => panic!("{}: there is no state {state}", specimen.id),
    }
    if let Some(time) = specimen.since_shown {
        stage.advance(time);
    } else {
        stage.settle();
    }
    if let Some(time) = specimen.time {
        stage.loop_at(time);
    }
    let shot = stage.shot(SCALE);
    let pixels = shot.pixels();
    let picture = Picture {
        width: pixels.width() as usize,
        height: pixels.height() as usize,
        pixels: pixels
            .as_slice()
            .iter()
            .map(|pixel| [pixel.r, pixel.g, pixel.b])
            .collect(),
    };
    (picture, stage)
}

struct Case<'a> {
    specimen: &'a Specimen,
    state: &'a str,
    mode: &'a str,
    web: Picture,
    slint: Picture,
    measured: &'a Measured,
}

impl Case<'_> {
    /// Says what is too far off.
    fn problems(&self, stage: &Stage) -> Vec<String> {
        let mut problems = Vec::new();
        self.compare_bounds(stage, &mut problems);
        self.compare_samples(&mut problems);
        self.compare_ink(&mut problems);
        self.compare_pixels(&mut problems);
        problems
    }

    fn compare_bounds(&self, stage: &Stage, problems: &mut Vec<String>) {
        let compare = |name: &str, web: Rect, slint: Rect, loose: &[String]| {
            let ends = |[x, y, width, height]: Rect| [x, y, x + width, y + height];
            let (web, slint) = (ends(web), ends(slint));
            let limit = |axis: &str| {
                if loose.iter().any(|loose| loose == axis) {
                    LOOSE_EDGE
                } else {
                    EDGE
                }
            };
            for (i, limit) in [EDGE, EDGE, limit("width"), limit("height")]
                .into_iter()
                .enumerate()
            {
                // Halves of a pixel are where both sides round differently.
                if (web[i] - slint[i]).abs() * SCALE > limit + 0.01 {
                    return Some(format!("{name} ends at {slint:?}, on the web at {web:?}"));
                }
            }
            None
        };
        problems.extend(compare(
            "the component",
            self.measured.root,
            bounds(&stage.component()),
            &self.specimen.loose,
        ));
        for (name, &web) in &self.measured.parts {
            problems.extend(match stage.part(name) {
                Some(part) => compare(name, web, bounds(&part), &[]),
                None => Some(format!("there is no {name}")),
            });
        }
    }

    fn compare_samples(&self, problems: &mut Vec<String>) {
        for (name, &[x, y]) in &self.specimen.samples {
            let at = |picture: &Picture| picture.at((x * SCALE) as usize, (y * SCALE) as usize);
            let (web, slint) = (at(&self.web), at(&self.slint));
            if distance(web, slint) > SAMPLE {
                problems.push(format!("{name} is {slint:?}, on the web {web:?}"));
            }
        }
    }

    fn compare_ink(&self, problems: &mut Vec<String>) {
        let texts = self
            .measured
            .text
            .iter()
            .map(|&rect| ("the text".to_owned(), rect, 2.0, TEXT_INK));
        let shapes = self
            .specimen
            .shapes
            .iter()
            .map(|(name, &rect)| (name.clone(), rect, 0.0, SHAPE_INK));
        for (name, rect, by, limit) in texts.chain(shapes) {
            let pixels = self.web.inside(rect, by);
            let (Some(web), Some(slint)) = (self.web.ink(&pixels), self.slint.ink(&pixels)) else {
                problems.push(format!("{name} is not there on both sides"));
                continue;
            };
            if (0..4).any(|i| web.extent[i].abs_diff(slint.extent[i]) > INK_EDGE) {
                problems.push(format!(
                    "{name} reaches to {:?}, on the web to {:?}",
                    slint.extent, web.extent
                ));
            }
            if distance(web.color, slint.color) > INK_COLOR {
                problems.push(format!(
                    "{name} is {:?}, on the web {:?}",
                    slint.color, web.color
                ));
            }
            let heavier = slint.heavier_than(&web);
            if heavier.abs() > limit {
                problems.push(format!("{name} is {:+.1}% heavier", heavier * 100.0));
            }
        }
    }

    fn compare_pixels(&self, problems: &mut Vec<String>) {
        let width = self.web.width;
        let edges = self.web.edges();
        let differs = |(x, y): (usize, usize)| {
            !edges[y * width + x] && distance(self.web.at(x, y), self.slint.at(x, y)) > PIXEL
        };
        let grown = if self.state == "focused" { 4.0 } else { 0.0 };
        let area = self.web.inside(self.measured.root, grown);
        let mut compared = vec![false; self.web.pixels.len()];
        for &(x, y) in &area {
            compared[y * width + x] = true;
        }
        let mut leave_out = |pixels: &[(usize, usize)]| {
            for &(x, y) in pixels {
                compared[y * width + x] = false;
            }
        };
        for &rect in &self.measured.text {
            leave_out(&self.web.inside(rect, 2.0));
        }
        for difference in &self.specimen.differences {
            let applies = |list: &[String], value: &str| {
                list.is_empty() || list.iter().any(|item| item == value)
            };
            if !applies(&difference.states, self.state) || !applies(&difference.modes, self.mode) {
                continue;
            }
            assert!(!difference.reason.is_empty());
            let mut pixels = difference
                .areas
                .iter()
                .flat_map(|&rect| self.web.inside(rect, 0.0))
                .collect::<Vec<_>>();
            pixels.sort_unstable();
            pixels.dedup();
            let share =
                pixels.iter().filter(|&&at| differs(at)).count() as f32 / pixels.len() as f32;
            if share > difference.share {
                problems.push(format!(
                    "{:.1}% of the known difference differs: {}",
                    share * 100.0,
                    difference.reason
                ));
            }
            leave_out(&pixels);
        }
        let marked = (0..compared.len())
            .map(|index| compared[index] && differs((index % width, index / width)))
            .collect::<Vec<_>>();
        let count = marked.iter().filter(|marked| **marked).count();
        let share = count as f32 / area.len() as f32;
        let piece = largest_piece(&marked, width);
        if share > SHARE || piece > PIECE {
            problems.push(format!(
                "{:.2}% of the pixels differ, {piece} of them in one piece",
                share * 100.0
            ));
        }
    }

    /// Where the pictures differ: the more, the brighter.
    fn difference(&self) -> Picture {
        let mut picture = Picture::filled(self.web.width, self.web.height, [0; 3]);
        for (index, pixel) in picture.pixels.iter_mut().enumerate() {
            let distance = distance(self.web.pixels[index], self.slint.pixels[index]);
            *pixel = [distance.saturating_mul(4); 3];
        }
        picture
    }
}

/// Compares every state of a specimen. Returns its part of the report and what
/// is too far off.
fn check(
    specimen: &Specimen,
    measurements: &BTreeMap<String, Measured>,
    report_dir: &Path,
) -> (String, Vec<String>) {
    let mut report = String::new();
    let sheet = Picture::read(&compare_file(&format!("reference/{}.png", specimen.id)));
    let [width, height] = specimen.size.map(|length| (length * SCALE) as usize);
    assert_eq!(
        (sheet.width, sheet.height),
        (width * specimen.states.len(), height * 2),
        "{}: run `pnpm capture`",
        specimen.id
    );
    let mut slint_sheet = Picture::filled(sheet.width, sheet.height, [0; 3]);
    let mut difference_sheet = slint_sheet.clone();
    let mut found = Vec::new();
    for (row, (mode, mode_name)) in [
        (AppearanceMode::Light, "light"),
        (AppearanceMode::Dark, "dark"),
    ]
    .into_iter()
    .enumerate()
    {
        for (column, state) in specimen.states.iter().enumerate() {
            let (left, top) = (column * width, row * height);
            let (slint, stage) = render(specimen, state, mode);
            let measured = &measurements[state];
            assert_eq!(
                measured.parts.keys().collect::<Vec<_>>(),
                specimen.parts.keys().collect::<Vec<_>>(),
                "{}: run `pnpm capture`",
                specimen.id
            );
            let case = Case {
                specimen,
                state,
                mode: mode_name,
                web: sheet.cut(left, top, width, height),
                slint,
                measured,
            };
            slint_sheet.paste(&case.slint, left, top);
            difference_sheet.paste(&case.difference(), left, top);
            for problem in case.problems(&stage) {
                found.push(format!("{} {state} {mode_name}: {problem}", specimen.id));
            }
        }
    }
    write!(
        report,
        "<h2>{}</h2><p>{}</p><ul>",
        specimen.id,
        specimen.states.join(", ")
    )
    .unwrap();
    for difference in &specimen.differences {
        write!(report, "<p>Known: {}</p>", difference.reason).unwrap();
    }
    for problem in &found {
        write!(report, "<li>{problem}</li>").unwrap();
    }
    report += "</ul>";
    for (name, picture) in [
        ("web", &sheet),
        ("slint", &slint_sheet),
        ("difference", &difference_sheet),
    ] {
        let file = format!("{}-{name}.png", specimen.id);
        picture.write(&report_dir.join(&file));
        write!(report, "<p>{name}</p><img src='{file}'>").unwrap();
    }
    (report, found)
}

#[test]
fn the_components_look_like_the_web() {
    let specimens = read_json::<Vec<Specimen>>("specimens.json");
    let measurements = read_json::<Measurements>("reference/measurements.json").specimens;
    let report_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("compare");
    fs::create_dir_all(&report_dir).unwrap();

    // Every thread has a Slint platform of its own.
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let mut checked = thread::scope(|scope| {
        let work = || {
            let mut checked = Vec::new();
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(specimen) = specimens.get(index) else {
                    return checked;
                };
                let result = check(specimen, &measurements[&specimen.id], &report_dir);
                checked.push((index, result));
            }
        };
        let running = (0..threads).map(|_| scope.spawn(work)).collect::<Vec<_>>();
        running
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect::<Vec<_>>()
    });
    checked.sort_by_key(|(index, _)| *index);

    let mut report = String::from(
        "<!doctype html><meta charset=utf-8><title>nyanpasu-material</title>\
         <style>body{font:14px system-ui;background:#808080}img{max-width:100%;display:block}\
         li{color:#600}</style>",
    );
    let mut problems = Vec::new();
    for (_, (part, found)) in checked {
        report += &part;
        problems.extend(found);
    }

    let page = report_dir.join("index.html");
    fs::write(&page, report).unwrap();
    assert!(
        problems.is_empty(),
        "{}\nsee {}",
        problems.join("\n"),
        page.display()
    );
}

/// Otherwise the limit for the weight of text would let the next one pass.
#[test]
fn the_text_limit_tells_weights_apart() {
    let measurements = read_json::<Measurements>("reference/measurements.json").specimens;
    let mut amounts = ["regular", "medium", "semibold"].map(|weight| {
        let id = format!("text-{weight}");
        let sheet = Picture::read(&compare_file(&format!("reference/{id}.png")));
        let light = sheet.cut(0, 0, sheet.width, sheet.height / 2);
        let pixels = light.inside(measurements[&id]["default"].text[0], 2.0);
        light.ink(&pixels).unwrap()
    });
    amounts.reverse();
    for pair in amounts.windows(2) {
        let heavier = pair[0].heavier_than(&pair[1]);
        println!("{:+.1}%", heavier * 100.0);
        assert!(heavier > TEXT_INK, "{heavier}");
    }
}
