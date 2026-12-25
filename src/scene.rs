//! Colors, fonts and the animated pixel-art agent icons.
//!
//! Every agent is a pixel penguin with a scarf in its own colour, and its own hat, eyewear and
//! something in its flipper. It moves with what the agent is doing: it blinks when idle, bobs,
//! flaps and glances around with sparks circling while working, smiles when done.

use eframe::egui::{Color32, FontFamily, FontId, Painter, Pos2, Rect, Stroke, vec2};
use std::f32::consts::TAU;

pub const PRIMARY: Color32 = Color32::from_rgb(98, 58, 184);
pub const GOLD: Color32 = Color32::from_rgb(214, 168, 52);
pub const CORAL: Color32 = Color32::from_rgb(240, 96, 77);
pub const TEAL: Color32 = Color32::from_rgb(13, 148, 136);
pub const AMBER: Color32 = Color32::from_rgb(214, 140, 20);
pub const GREEN: Color32 = Color32::from_rgb(34, 160, 100);
pub const RED: Color32 = Color32::from_rgb(220, 60, 70);
pub const ACCENTS: [Color32; 4] = [PRIMARY, CORAL, TEAL, GOLD];

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn dark(c: Color32, k: f32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
}

pub fn light(c: Color32, k: f32) -> Color32 {
    let f = |v: u8| (v as f32 + (255.0 - v as f32) * k) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semi".into()))
}

pub fn cat_color(cat: &str) -> Color32 {
    match cat {
        "Thinking" => Color32::from_rgb(214, 64, 120),
        "Writing" => AMBER,
        "Wiki & research" => TEAL,
        "Motion" => Color32::from_rgb(124, 77, 255),
        "UI build" => GREEN,
        "Local" => Color32::from_rgb(230, 110, 40),
        _ => Color32::from_rgb(130, 134, 150),
    }
}

pub const HATS: [&str; 11] = ["None", "Top hat", "Cap", "Beanie", "Crown", "Party hat", "Chef hat", "Wizard hat", "Headphones", "Hard hat", "Beret"];
pub const SPECS: [&str; 6] = ["None", "Round glasses", "Sunglasses", "Monocle", "Visor", "Eye patch"];
pub const ITEMS: [&str; 9] = ["None", "Coffee", "Pencil", "Book", "Laptop", "Magnifier", "Wrench", "Paintbrush", "Clipboard"];

/// What a penguin wears and holds: indexes into HATS, SPECS and ITEMS.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub hat: u8,
    pub specs: u8,
    pub item: u8,
}

/// What the icon shows.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Idle,
    Busy,
    Waiting,
    Done,
    Error,
}

/// The penguin, 16 by 16. B body, W belly and face, E eyes, O beak, F feet, S scarf,
/// L and R the flippers (drawn separately so they can flap).
const PENGUIN: [&str; 16] = [
    "......BBBB......",
    "....BBBBBBBB....",
    "...BBBBBBBBBB...",
    "..BBBWWBBWWBBB..",
    "..BBWWWWWWWWBB..",
    "..BBWEWWWWEWBB..",
    "..BBWWWOOWWWBB..",
    "..BBBWWOOWWBBB..",
    ".BSSSSSSSSSSSSB.",
    "LLBBWWWWWWWSBBRR",
    "LL.BWWWWWWWSB.RR",
    "L..BWWWWWWWWB..R",
    "...BWWWWWWWWB...",
    "...BBWWWWWWBB...",
    "....BBBBBBBB....",
    "...FFF....FFF...",
];

/// Draws pixels on a grid: `at(x, y)` is the top-left of grid cell (x, y).
struct Grid<'a> {
    p: &'a Painter,
    o: Pos2,
    s: f32,
    pale: bool,
}

impl Grid<'_> {
    fn px(&self, x: f32, y: f32, c: Color32) {
        let c = if self.pale { light(c, 0.45) } else { c };
        // a hair of overlap hides the seams between pixels
        self.p.rect_filled(Rect::from_min_size(self.o + vec2(x * self.s, y * self.s), vec2(self.s + 0.4, self.s + 0.4)), 0.0, c);
    }

    /// Draws a small picture: each character maps to a colour, '.' is empty.
    fn art(&self, x: f32, y: f32, rows: &[&str], pal: &dyn Fn(char) -> Option<Color32>) {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                if let Some(c) = pal(ch) {
                    self.px(x + i as f32, y + j as f32, c);
                }
            }
        }
    }
}

const INK: Color32 = Color32::from_rgb(22, 22, 32);
const BODY: Color32 = Color32::from_rgb(66, 72, 108);
const BELLY: Color32 = Color32::from_rgb(250, 250, 252);
const BEAK: Color32 = Color32::from_rgb(246, 156, 40);
const BLACK: Color32 = Color32::from_rgb(28, 28, 36);
const GREY: Color32 = Color32::from_rgb(160, 164, 178);
const WOOD: Color32 = Color32::from_rgb(150, 100, 60);

/// Draws an agent's pixel penguin centred on `c`, about `2r` wide. `seed` keeps agents out of step.
pub fn icon(p: &Painter, c: Pos2, r: f32, look: Look, col: Color32, mood: Mood, t: f64, seed: f32) {
    let t = t as f32 + seed * 17.0;
    let busy = mood == Mood::Busy;
    let s = r / 7.5;
    // whole-pixel movement keeps the pixel look: busy penguins hop, idle ones bob now and then
    let hop = if busy { if (t * 6.0).sin() > 0.3 { -1.0 } else { 0.0 } } else if (t * 0.8).sin() > 0.97 { -1.0 } else { 0.0 };
    let o = c - vec2(10.0 * s, 12.0 * s) + vec2(0.0, hop * s);
    let g = Grid { p, o, s, pale: mood == Mood::Waiting };
    let shadow = Grid { p, o: c - vec2(10.0 * s, 12.0 * s), s, pale: false };
    for x in 5..15 {
        shadow.px(x as f32, 20.0, Color32::from_black_alpha(if (5..15).contains(&x) && !(x == 5 || x == 14) { 34 } else { 18 }));
    }
    let scarf = col;
    let flap = if busy && (t * 9.0).sin() > 0.0 { -1.0 } else { 0.0 };
    // body (penguin cells start at grid column 2, row 4)
    for (j, row) in PENGUIN.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            let (x, y) = (i as f32 + 2.0, j as f32 + 4.0);
            let cc = match ch {
                'B' => BODY,
                'W' | 'E' => BELLY,
                'O' => BEAK,
                'F' => BEAK,
                'S' => scarf,
                'L' => {
                    g.px(x, y + flap, BODY);
                    continue;
                }
                'R' => {
                    g.px(x, y + flap, BODY);
                    continue;
                }
                _ => continue,
            };
            g.px(x, y, cc);
        }
    }
    // a little shine on the head
    g.px(7.0, 5.0, light(BODY, 0.35));
    g.px(6.0, 6.0, light(BODY, 0.2));

    // eyes: cells (7, 9) and (12, 9)
    let blink = ((t * 0.9 + seed * 3.0) % 4.2) < 0.15;
    let glance = if busy { ((t * 1.3).sin() * 1.4).round().clamp(-1.0, 1.0) } else { 0.0 };
    for ex in [7.0f32, 12.0] {
        match mood {
            Mood::Done => {
                g.px(ex - 1.0, 9.0, INK);
                g.px(ex, 8.0, INK);
                g.px(ex + 1.0, 9.0, INK);
            }
            Mood::Error => {
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
                    g.px(ex + dx, 9.0 + dy, INK);
                }
            }
            _ if blink || mood == Mood::Waiting => {
                p.rect_filled(Rect::from_min_size(o + vec2(ex * s, 9.6 * s), vec2(s + 0.4, s * 0.45)), 0.0, if g.pale { light(INK, 0.45) } else { INK });
            }
            _ => g.px(ex + glance, 9.0, INK),
        }
    }
    if mood == Mood::Done {
        g.px(5.0, 10.0, Color32::from_rgb(250, 160, 170));
        g.px(14.0, 10.0, Color32::from_rgb(250, 160, 170));
    }

    eyewear(&g, look.specs, t);
    hat(&g, look.hat, col, t);
    item(&g, look.item, col, flap, busy, t);

    // around the icon
    match mood {
        Mood::Busy => {
            // three sparks circling, snapped to the pixel grid
            for k in 0..3 {
                let a = t * 3.0 + k as f32 * TAU / 3.0;
                let (x, y) = ((10.0 + 12.0 * a.cos()).round(), (12.0 + 11.0 * a.sin()).round());
                let base = Grid { p, o: c - vec2(10.0 * s, 12.0 * s), s, pale: false };
                base.px(x, y, if k == 0 { GOLD } else { light(GOLD, 0.3 + 0.2 * k as f32) });
            }
        }
        Mood::Waiting => {
            for k in 0..3 {
                let on = ((t * 2.5) as i32).rem_euclid(4) > k;
                if on {
                    Grid { p, o, s, pale: false }.px(15.0 + k as f32 * 2.0, 2.0, AMBER);
                }
            }
        }
        Mood::Done | Mood::Error => {
            // a smooth badge at the top right, drawn over the pixels
            let bc = c + vec2(8.5 * s, -8.5 * s);
            let br = 3.0 * s;
            let bg = if mood == Mood::Done { GREEN } else { RED };
            p.circle(bc, br, bg, Stroke::new((0.5 * s).max(1.0), Color32::WHITE));
            let w = Stroke::new((0.75 * s).max(1.2), Color32::WHITE);
            if mood == Mood::Done {
                p.line(vec![bc + vec2(-1.4 * s, 0.1 * s), bc + vec2(-0.4 * s, 1.1 * s), bc + vec2(1.5 * s, -1.0 * s)], w);
            } else {
                p.line_segment([bc + vec2(0.0, -1.6 * s), bc + vec2(0.0, 0.5 * s)], w);
                p.circle_filled(bc + vec2(0.0, 1.5 * s), 0.45 * s, Color32::WHITE);
            }
        }
        Mood::Idle => {}
    }
}

fn hat(g: &Grid, kind: u8, col: Color32, t: f32) {
    let dark = dark(col, 0.7);
    let pal = |ch: char| -> Option<Color32> {
        Some(match ch {
            'K' => BLACK,
            'R' => Color32::from_rgb(200, 50, 60),
            'C' => col,
            'D' => dark,
            'W' => BELLY,
            'g' => Color32::from_rgb(150, 152, 168),
            'G' => GOLD,
            'H' => dark_gold(),
            'U' => Color32::from_rgb(70, 120, 230),
            'Y' => Color32::from_rgb(250, 204, 40),
            'O' => Color32::from_rgb(220, 140, 20),
            'P' => Color32::from_rgb(96, 64, 176),
            'S' => if (t * 3.0).sin() > 0.0 { Color32::from_rgb(255, 236, 120) } else { Color32::from_rgb(250, 204, 40) },
            _ => return None,
        })
    };
    match kind {
        1 => g.art(5.0, 0.0, &["..KKKKKK..", "..KKKKKK..", "..KKKKKK..", "..RRRRRR..", "KKKKKKKKKK"], &pal),
        2 => g.art(6.0, 2.0, &["..CCCC.....", ".CCWCCC....", "CCCCCCCCCDD"], &pal),
        3 => g.art(6.0, 2.0, &["...WW...", "..CCCC..", ".CCCCCC.", "DDDDDDDD"], &pal),
        4 => g.art(7.0, 1.0, &["G.GG.G", "GGGGGG", "GRGGUG", "HHHHHH"], &pal),
        5 => g.art(7.0, 0.0, &["..W..", "..C..", ".CYC.", ".YCY.", "CYCYC"], &pal),
        6 => g.art(6.0, 0.0, &[".gWWWWg.", "gWWWWWWg", "gWWWWWWg", ".gWWWWg.", ".gggggg."], &pal),
        7 => g.art(5.0, 0.0, &["....PP....", "...PPS....", "...PPPP...", "..PPSPPP..", "PPPPPPPPPP"], &pal),
        8 => g.art(4.0, 3.0, &["...KKKKKK...", "..K......K..", ".K........K.", "CC........CC", "CC........CC", "CC........CC"], &pal),
        9 => g.art(5.0, 1.0, &["...YYYY...", "..YYWYYY..", ".YYYYYYYY.", "OOOOOOOOOO"], &pal),
        10 => g.art(6.0, 2.0, &["....D...", "..CCCCC.", "CCCCCCCC"], &pal),
        _ => {}
    }
}

fn dark_gold() -> Color32 {
    dark(GOLD, 0.75)
}

fn eyewear(g: &Grid, kind: u8, t: f32) {
    let frame = Color32::from_rgb(70, 52, 40);
    let ring = |cx: f32, c: Color32| {
        for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
            g.px(cx + dx, 9.0 + dy, c);
        }
    };
    match kind {
        1 => {
            ring(7.0, frame);
            ring(12.0, frame);
            g.px(9.0, 9.0, frame);
            g.px(10.0, 9.0, frame);
        }
        2 => {
            for x in [5.0, 6.0, 7.0, 8.0, 11.0, 12.0, 13.0, 14.0] {
                g.px(x, 9.0, BLACK);
                g.px(x, 10.0, BLACK);
            }
            for x in 4..16 {
                if !(9..11).contains(&x) {
                    continue;
                }
                g.px(x as f32, 9.0, BLACK);
            }
            g.px(6.0, 9.0, Color32::from_rgb(120, 130, 160));
            g.px(12.0, 9.0, Color32::from_rgb(120, 130, 160));
        }
        3 => {
            ring(12.0, GOLD);
            g.px(13.0, 11.0, GOLD);
            g.px(14.0, 12.0, GOLD);
        }
        4 => {
            let glow = if (t * 2.0).sin() > 0.6 { Color32::from_rgb(140, 240, 255) } else { Color32::from_rgb(60, 200, 230) };
            for x in 4..16 {
                g.px(x as f32, 9.0, Color32::from_rgb(40, 150, 190));
                g.px(x as f32, 10.0, Color32::from_rgb(30, 110, 150));
            }
            g.px(6.0 + ((t * 4.0) as i32).rem_euclid(8) as f32, 9.0, glow);
        }
        5 => {
            for x in 4..16 {
                g.px(x as f32, if x < 10 { 8.0 } else { 7.0 }, BLACK);
            }
            for (x, y) in [(6.0, 9.0), (7.0, 9.0), (8.0, 9.0), (6.0, 10.0), (7.0, 10.0), (8.0, 10.0)] {
                g.px(x, y, BLACK);
            }
        }
        _ => {}
    }
}

fn item(g: &Grid, kind: u8, col: Color32, flap: f32, busy: bool, t: f32) {
    // held up by the right flipper, so it moves with it
    let y = flap;
    let wiggle = if busy && (t * 8.0).sin() > 0.0 { -1.0 } else { 0.0 };
    let steam = (t * 3.0).sin() > 0.0;
    let pal = |ch: char| -> Option<Color32> {
        Some(match ch {
            'K' => BLACK,
            'R' => Color32::from_rgb(214, 70, 70),
            'C' => col,
            'W' => BELLY,
            'g' => GREY,
            'd' => Color32::from_rgb(110, 114, 128),
            'Y' => Color32::from_rgb(250, 204, 40),
            'P' => Color32::from_rgb(244, 140, 170),
            'U' => Color32::from_rgb(60, 110, 200),
            'T' => if busy && (t * 6.0).sin() > 0.0 { Color32::from_rgb(160, 250, 220) } else { Color32::from_rgb(90, 200, 230) },
            'L' => Color32::from_rgb(190, 230, 250),
            'H' => WOOD,
            's' => Color32::from_rgb(200, 200, 210),
            _ => return None,
        })
    };
    match kind {
        1 => {
            g.art(17.0, 10.0 + y, &[if steam { ".s.s" } else { "s.s." }, "RRR.", "RRRR", "RRR."], &pal);
        }
        2 => g.art(17.0, 9.0 + y + wiggle, &["...P", "..Y.", ".Y..", "K..."], &pal),
        3 => g.art(17.0, 11.0 + y, &["UUUU", "UUUW", "UUUW", "UUUU"], &pal),
        4 => g.art(17.0, 10.0 + y, &["KKKK.", "KTTK.", "KTTK.", "KKKK.", "ggggg"], &pal),
        5 => g.art(17.0, 9.0 + y + wiggle, &[".KK.", "KLLK", "KLLK", ".KK.", "H..."], &pal),
        6 => g.art(17.0, 10.0 + y + wiggle, &["g.g", "ggg", ".g.", ".g.", ".d."], &pal),
        7 => g.art(17.0, 9.0 + y + wiggle, &["...C", "..s.", ".H..", "H..."], &pal),
        8 => g.art(17.0, 10.0 + y, &[".gg.", "HWWH", "HKWH", "HWKH", "HHHH"], &pal),
        _ => {}
    }
}
