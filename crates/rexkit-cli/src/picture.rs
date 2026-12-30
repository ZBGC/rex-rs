//! Makes a picture of what a block shows, with its canvases and images, which a screen as text leaves out.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::Result;
use image::{imageops, Rgba, RgbaImage};
use std::{
    collections::HashMap,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The pixels of a cell, which are also what the kit draws with when no app says otherwise.
pub(crate) const CELL: (u32, u32) = (14, 28);
const PAPER: Color = [0x16, 0x16, 0x1e];
const INK: Color = [0xe4, 0xe4, 0xec];

type Color = [u8; 3];

/// The marks by which the kitty graphics protocol numbers rows and columns, as the kit has them.
fn marks() -> HashMap<char, u32> {
    let (_, list) = crate::KIT
        .split_once("local MARKS = {}")
        .unwrap_or_default();
    let (list, _) = list.split_once("):gmatch").unwrap_or_default();
    list.split(|c: char| !c.is_ascii_hexdigit())
        .filter(|code| code.len() == 4)
        .filter_map(|code| char::from_u32(u32::from_str_radix(code, 16).ok()?))
        .zip(0..)
        .collect()
}

/// The first 16 colors are the terminal's own, so these are only close.
const BASIC: [Color; 16] = [
    [0x1d, 0x1f, 0x21],
    [0xe0, 0x6c, 0x75],
    [0x98, 0xc3, 0x79],
    [0xe5, 0xc0, 0x7b],
    [0x61, 0xaf, 0xef],
    [0xc6, 0x78, 0xdd],
    [0x56, 0xb6, 0xc2],
    [0xd0, 0xd0, 0xd8],
    [0x6b, 0x6b, 0x78],
    [0xff, 0x7b, 0x85],
    [0xb1, 0xdc, 0x92],
    [0xff, 0xd8, 0x8f],
    [0x7c, 0xc4, 0xff],
    [0xdc, 0x91, 0xf2],
    [0x6f, 0xd3, 0xe0],
    [0xff, 0xff, 0xff],
];

fn indexed(index: u8) -> Color {
    match index {
        0..=15 => BASIC[usize::from(index)],
        16..=231 => {
            let index = index - 16;
            [index / 36, index / 6 % 6, index % 6]
                .map(|step| if step == 0 { 0 } else { 55 + step * 40 })
        }
        _ => [8 + (index - 232) * 10; 3],
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // That is what a terminal has.
struct Style {
    ink: Option<Color>,
    paper: Option<Color>,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
}

impl Style {
    /// Follows the numbers of an escape sequence that ends in `m`.
    fn change(&mut self, sequence: &str) {
        let mut codes = sequence.split(';').map(|code| {
            // After a colon is a detail, such as the kind of underline.
            code.split(':')
                .next()
                .unwrap_or("")
                .parse::<u8>()
                .unwrap_or(0)
        });
        while let Some(code) = codes.next() {
            match code {
                0 => *self = Self::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 => self.underline = true,
                7 => self.inverse = true,
                22 => (self.bold, self.dim) = (false, false),
                23 => self.italic = false,
                24 => self.underline = false,
                27 => self.inverse = false,
                30..=37 => self.ink = Some(indexed(code - 30)),
                90..=97 => self.ink = Some(indexed(code - 82)),
                39 => self.ink = None,
                40..=47 => self.paper = Some(indexed(code - 40)),
                100..=107 => self.paper = Some(indexed(code - 92)),
                49 => self.paper = None,
                38 | 48 => {
                    let mut next = || codes.next().unwrap_or(0);
                    let color = match next() {
                        2 => [next(), next(), next()],
                        _ => indexed(next()),
                    };
                    *(if code == 38 {
                        &mut self.ink
                    } else {
                        &mut self.paper
                    }) = Some(color);
                }
                _ => {}
            }
        }
    }

    fn colors(self) -> (Color, Option<Color>) {
        let ink = self.ink.unwrap_or(INK);
        if self.inverse {
            (self.paper.unwrap_or(PAPER), Some(ink))
        } else {
            (ink, self.paper)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Cell {
    x: u32,
    y: u32,
    wide: u32,
    text: String,
    style: Style,
}

/// How many cells a character takes. Close enough for a picture.
const fn width(c: char) -> u32 {
    match c as u32 {
        0x300..=0x36f
        | 0x200b..=0x200f
        | 0x20d0..=0x20ff
        | 0xfe00..=0xfe0f
        | 0x1_f3fb..=0x1_f3ff => 0,
        0x1100..=0x115f
        | 0x2e80..=0xa4cf
        | 0xac00..=0xd7a3
        | 0xf900..=0xfaff
        | 0xfe30..=0xfe6f
        | 0xff00..=0xff60
        | 0x1_f300..=0x1_f64f
        | 0x1_f680..=0x1_f6ff
        | 0x1_f900..=0x1_f9ff
        | 0x2_0000..=0x3_fffd => 2,
        _ => 1,
    }
}

/// Reads what `rex capture --format vt` prints.
fn read(screen: &str, marks: &HashMap<char, u32>) -> Vec<Cell> {
    let mut cells: Vec<Cell> = Vec::new();
    let (mut x, mut y, mut style) = (0, 0, Style::default());
    let mut chars = screen.chars();
    while let Some(c) = chars.next() {
        match c {
            '\n' => (x, y) = (0, y + 1),
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    let mut codes = String::new();
                    let last = chars.by_ref().find(|c| {
                        let ends = matches!(c, '@'..='~');
                        if !ends {
                            codes.push(*c);
                        }
                        ends
                    });
                    if last == Some('m') {
                        style.change(&codes);
                    }
                }
                Some(']') => {
                    // Such as a link. It ends with a bell, or an escape and a backslash.
                    let _ = chars.by_ref().find(|c| matches!(c, '\u{7}' | '\\'));
                }
                _ => {}
            },
            _ if c.is_control() => {}
            _ => {
                let of_picture = marks.contains_key(&c)
                    && cells
                        .last()
                        .is_some_and(|cell| cell.text.starts_with(PLACEHOLDER));
                if of_picture || width(c) == 0 {
                    if let Some(cell) = cells.last_mut() {
                        cell.text.push(c);
                    }
                    continue;
                }
                let wide = width(c);
                cells.push(Cell {
                    x,
                    y,
                    wide,
                    text: c.into(),
                    style,
                });
                x += wide;
            }
        }
    }
    cells
}

const PLACEHOLDER: char = '\u{10EEEE}';

/// Whether a block shows a picture.
pub(crate) fn has_pictures(screen: &str) -> bool {
    screen.contains(PLACEHOLDER)
}

/// A screen as text, with spaces where the pictures are.
pub(crate) fn without_pictures(screen: &str) -> String {
    let marks = marks();
    let mut text = String::new();
    let mut inside = false;
    for c in screen.chars() {
        if c == PLACEHOLDER {
            text.push(' ');
            inside = true;
        } else if !(inside && marks.contains_key(&c)) {
            text.push(c);
            inside = false;
        }
    }
    let rows: Vec<&str> = text.lines().map(str::trim_end).collect();
    rows.join("\n").trim_end().to_owned()
}

/// Finds what the kit wrote about the picture `id`.
fn asked(id: u32) -> Option<String> {
    let mut found: Vec<_> = fs::read_dir("/tmp")
        .ok()?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            entry.file_name().to_str()?.strip_prefix("rexkit-")?;
            let file = entry.path().join(id.to_string());
            Some((fs::metadata(&file).ok()?.modified().ok()?, file))
        })
        .collect();
    found.sort();
    fs::read_to_string(found.pop()?.1).ok()
}

struct Picture {
    pixels: RgbaImage,
    behind: u32,
}

fn stretched(path: &str, columns: u32, rows: u32) -> Result<RgbaImage> {
    let picture = image::open(Path::new(path))
        .map_err(|err| format!("{path}: {err}"))?
        .to_rgba8();
    let (wide, tall) = (columns * CELL.0, rows * CELL.1);
    if picture.dimensions() == (wide, tall) {
        return Ok(picture);
    }
    Ok(imageops::resize(
        &picture,
        wide,
        tall,
        imageops::FilterType::Triangle,
    ))
}

fn load(id: u32) -> Result<Picture> {
    let line = asked(id).ok_or("a picture is gone")?;
    let parts: Vec<&str> = line.splitn(6, ' ').collect();
    let [columns, rows, _, _, behind, path] = parts[..] else {
        return Err("a picture isn't ready".into());
    };
    Ok(Picture {
        pixels: stretched(path, columns.parse()?, rows.parse()?)?,
        behind: behind.parse()?,
    })
}

/// The letters, as SVG. Each has its own place, because no font is exactly as wide as the cells.
fn letters(cells: &[Cell], size: (u32, u32)) -> String {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"0 0 {0} {1}\">",
        size.0, size.1
    );
    for cell in cells {
        let (x, y) = (cell.x * CELL.0, cell.y * CELL.1);
        let ([red, green, blue], _) = cell.style.colors();
        let opacity = if cell.style.dim { 0.6 } else { 1.0 };
        let color = format!("fill=\"#{red:02x}{green:02x}{blue:02x}\" opacity=\"{opacity}\"");
        if cell.style.underline {
            let _ = write!(
                svg,
                "<rect x=\"{x}\" y=\"{}\" width=\"{}\" height=\"2\" {color}/>",
                y + 25,
                cell.wide * CELL.0
            );
        }
        if cell.text.trim().is_empty() {
            continue;
        }
        let text = cell.text.replace('&', "&amp;").replace('<', "&lt;");
        let weight = if cell.style.bold { "bold" } else { "normal" };
        let slant = if cell.style.italic {
            "italic"
        } else {
            "normal"
        };
        let _ = write!(
            svg,
            "<text x=\"{x}\" y=\"{}\" font-family=\"Menlo, DejaVu Sans Mono, monospace\" font-size=\"23.2\" \
             font-weight=\"{weight}\" font-style=\"{slant}\" {color}>{text}</text>",
            y + 21
        );
    }
    svg.push_str("</svg>");
    svg
}

/// Files for the drawing, which are deleted in the end.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn draw_svg(svg: &str, dir: &Path) -> Result<RgbaImage> {
    let (source, png) = (dir.join("text.svg"), dir.join("text.png"));
    fs::write(&source, svg)?;
    let mut problem = String::new();
    for (program, before, between) in [
        ("sips", &["-s", "format", "png"][..], "--out"),
        ("rsvg-convert", &[], "-o"),
        ("convert", &["-background", "none"], ""),
    ] {
        let mut command = Command::new(program);
        command.args(before).arg(&source);
        if !between.is_empty() {
            command.arg(between);
        }
        let Ok(output) = command.arg(&png).output() else {
            continue;
        };
        if output.status.success() && png.exists() {
            return Ok(image::open(&png)?.to_rgba8());
        }
        String::from_utf8_lossy(&output.stderr)
            .trim()
            .clone_into(&mut problem);
    }
    if problem.is_empty() {
        "a picture of a block needs rsvg-convert or ImageMagick".clone_into(&mut problem);
    }
    Err(problem.into())
}

/// Draws what `rex capture --format vt` printed for a block of `size` cells, and saves it in `out`.
pub(crate) fn save(screen: &str, size: (u32, u32), dir: &Path, out: &Path) -> Result<()> {
    let marks = marks();
    let cells = read(screen, &marks);
    let pixels = (size.0 * CELL.0, size.1 * CELL.1);
    let solid = |[r, g, b]: Color| Rgba([r, g, b, 255]);
    let mut page = RgbaImage::from_pixel(pixels.0, pixels.1, solid(PAPER));

    let mut pictures: HashMap<u32, Picture> = HashMap::new();
    let (shown, text): (Vec<_>, Vec<_>) = cells
        .into_iter()
        .filter(|cell| cell.x < size.0 && cell.y < size.1)
        .partition(|cell| cell.text.starts_with(PLACEHOLDER));
    let id_of = |cell: &Cell| {
        cell.style
            .ink
            .map(|[r, g, b]| u32::from_be_bytes([0, r, g, b]))
    };
    for id in shown.iter().filter_map(id_of) {
        if let std::collections::hash_map::Entry::Vacant(place) = pictures.entry(id) {
            place.insert(load(id)?);
        }
    }
    if let Some(behind) = pictures.values().map(|one| one.behind).find(|id| *id != 0) {
        let line = asked(behind).ok_or("the background is gone")?;
        let parts: Vec<&str> = line.splitn(3, ' ').collect();
        if let [columns, rows, path] = parts[..] {
            let back = stretched(path, columns.parse()?, rows.parse()?)?;
            imageops::overlay(&mut page, &back, 0, 0);
        }
    }
    let place = |x: u32, y: u32| (i64::from(x * CELL.0), i64::from(y * CELL.1));
    for cell in shown.iter().chain(&text) {
        if let (_, Some(paper)) = cell.style.colors() {
            let (x, y) = place(cell.x, cell.y);
            let fill = RgbaImage::from_pixel(cell.wide * CELL.0, CELL.1, solid(paper));
            imageops::replace(&mut page, &fill, x, y);
        }
    }
    for cell in &shown {
        let mut at = cell
            .text
            .chars()
            .skip(1)
            .filter_map(|mark| marks.get(&mark));
        let (Some(row), Some(column)) = (at.next(), at.next()) else {
            continue;
        };
        let Some(picture) = id_of(cell).and_then(|id| pictures.get(&id)) else {
            continue;
        };
        let (x, y) = place(cell.x, cell.y);
        let part = imageops::crop_imm(
            &picture.pixels,
            column * CELL.0,
            row * CELL.1,
            CELL.0,
            CELL.1,
        );
        imageops::overlay(&mut page, &part.to_image(), x, y);
    }
    if text
        .iter()
        .any(|cell| cell.style.underline || !cell.text.trim().is_empty())
    {
        let scratch = Scratch(dir.join("picture"));
        fs::create_dir_all(&scratch.0)?;
        let letters = draw_svg(&letters(&text, pixels), &scratch.0)?;
        imageops::overlay(&mut page, &letters, 0, 0);
    }
    page.save_with_format(out, image::ImageFormat::Png)
        .map_err(|err| format!("can't write {}: {err}", out.display()).into())
}

/// How two pictures differ, if anyone could see it.
pub(crate) fn difference(old: &Path, new: &Path) -> Result<Option<String>> {
    let read = |path: &Path| -> Result<RgbaImage> {
        let picture = image::open(path).map_err(|err| format!("{}: {err}", path.display()))?;
        Ok(picture.to_rgba8())
    };
    let (old, new) = (read(old)?, read(new)?);
    if old.dimensions() != new.dimensions() {
        return Ok(Some(format!(
            "the size changed from {:?} to {:?} pixels",
            old.dimensions(),
            new.dimensions()
        )));
    }
    // Edges of letters can differ a little between computers.
    let far = |(a, b): (&Rgba<u8>, &Rgba<u8>)| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > 40);
    let count = old
        .pixels()
        .zip(new.pixels())
        .filter(|pair| far(*pair))
        .count();
    let all = old.pixels().len();
    Ok((count * 2000 > all).then(|| {
        #[allow(clippy::cast_precision_loss)]
        let percent = count as f64 / all as f64 * 100.0;
        format!("it looks different, in {percent:.1}% of the picture")
    }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    #[test]
    fn sees_a_change_but_not_a_shade() {
        let dir = std::env::temp_dir().join(format!("rexkit-difference-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let save = |name: &str, change: &dyn Fn(&mut RgbaImage)| {
            let mut picture = RgbaImage::from_pixel(100, 100, Rgba([20, 20, 20, 255]));
            change(&mut picture);
            let path = dir.join(name);
            picture.save(&path).unwrap();
            path
        };
        let one = save("one.png", &|_| {});
        let shade = save("shade.png", &|page| {
            page.put_pixel(1, 1, Rgba([40, 40, 40, 255]));
        });
        let other = save("other.png", &|page| {
            for x in 0..50 {
                page.put_pixel(x, 5, Rgba([255, 0, 0, 255]));
            }
        });
        assert_eq!(difference(&one, &shade).unwrap(), None);
        assert!(difference(&one, &other).unwrap().unwrap().contains("0.5%"));
        fs::remove_dir_all(dir).unwrap();
    }

    use super::*;

    #[test]
    fn reads_colors_and_the_cells_of_pictures() {
        let marks = marks();
        assert_eq!(marks.len(), 160);
        assert_eq!((marks[&'\u{305}'], marks[&'\u{30d}']), (0, 1));
        let screen = "\u{1b}[1;38;2;1;2;3mA\u{1b}[0m \u{1b}[44m你\r\n\u{1b}[0m\u{1b}[38;2;0;1;2m\u{10EEEE}\u{305}\u{30d}\u{10EEEE}\u{305}\u{30e}";
        let cells = read(screen, &marks);
        let at: Vec<_> = cells
            .iter()
            .map(|cell| (cell.x, cell.y, cell.wide))
            .collect();
        assert_eq!(at, [(0, 0, 1), (1, 0, 1), (2, 0, 2), (0, 1, 1), (1, 1, 1)]);
        assert!(cells[0].style.bold && cells[0].style.ink == Some([1, 2, 3]));
        assert_eq!(cells[2].style.paper, Some(BASIC[4]));
        assert_eq!(cells[4].text, "\u{10EEEE}\u{305}\u{30e}");
        assert_eq!(
            without_pictures("a\u{10EEEE}\u{305}\u{30d}b\u{10EEEE}\u{305}\u{30e}\n"),
            "a b"
        );
    }

    #[test]
    fn colors_by_number() {
        assert_eq!(indexed(196), [255, 0, 0]);
        assert_eq!(indexed(232), [8, 8, 8]);
        let mut style = Style::default();
        style.change("7;38;5;196");
        assert_eq!(style.colors(), (PAPER, Some([255, 0, 0])));
    }
}
