//! Colors, fonts and the animated agent icons.
//!
//! Each agent is drawn as a small character in its own color, in one of several styles.
//! The icon moves with what the agent is doing: it breathes and blinks when idle, bobs and
//! looks around with a spinning ring while working, smiles when done and frowns on errors.

use eframe::egui::{Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::{PI, TAU};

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

/// The icon styles, in the order of `Agent::icon`.
pub const ICONS: [&str; 5] = ["Orb", "Bot", "Blob", "Cat", "Ghost"];

/// What the icon shows.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Idle,
    Busy,
    Waiting,
    Done,
    Error,
}

fn ring(c: Pos2, rx: f32, ry: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            pos2(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn arc(c: Pos2, r: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

/// Draws an agent's icon centred on `c` with radius `r`. `seed` keeps agents out of step.
pub fn icon(p: &Painter, c: Pos2, r: f32, style: u8, col: Color32, mood: Mood, t: f64, seed: f32) {
    let t = t as f32 + seed * 17.0;
    let busy = mood == Mood::Busy;
    let style = style % ICONS.len() as u8;
    // idle agents breathe, busy ones bob, ghosts float
    let s = if busy { 1.0 } else { 1.0 + 0.035 * (t * 2.1).sin() };
    let bob = if busy { -(t * 7.0).sin().abs() * r * 0.09 } else { 0.0 };
    let float = if style == 4 { (t * 1.7).sin() * r * 0.07 } else { 0.0 };
    let ground = c.y + r * 1.04;
    let c = c + vec2(0.0, bob + float);
    let body = if mood == Mood::Waiting { light(col, 0.35) } else { col };
    let hi = light(body, 0.4);
    let shade = dark(body, 0.78);
    let ink = Color32::from_rgb(30, 28, 44);
    p.add(Shape::convex_polygon(ring(pos2(c.x, ground), r * 0.6 * s, r * 0.11, 24), Color32::from_black_alpha(30), Stroke::NONE));

    let (eye_y, eye_dx);
    match style {
        1 => {
            // bot: rounded head with a visor, ears and an antenna light
            let (w, h) = (r * 1.62 * s, r * 1.42 * s);
            let head = Rect::from_center_size(c, vec2(w, h));
            for x in [head.left() - r * 0.06, head.right() + r * 0.06] {
                p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(r * 0.18, r * 0.5)), r * 0.06, shade);
            }
            let tip = pos2(c.x, head.top() - r * 0.34 + (t * 3.0).sin() * r * 0.04);
            p.line_segment([pos2(c.x, head.top()), tip], Stroke::new(r * 0.07, shade));
            let lamp = if busy { light(GOLD, 0.25 + 0.25 * (t * 8.0).sin()) } else { hi };
            p.circle_filled(tip, r * 0.11, lamp);
            p.rect_filled(head, r * 0.34, body);
            p.rect_filled(Rect::from_min_size(head.min + vec2(r * 0.14, r * 0.08), vec2(w * 0.38, h * 0.14)), r * 0.08, hi.gamma_multiply(0.5));
            let visor = Rect::from_center_size(c + vec2(0.0, -r * 0.04), vec2(w * 0.78, h * 0.4));
            p.rect_filled(visor, r * 0.18, ink);
            eye_y = visor.center().y;
            eye_dx = r * 0.3;
        }
        2 => {
            // blob: a wobbly drop
            let n = 44;
            let pts: Vec<Pos2> = (0..n)
                .map(|i| {
                    let a = i as f32 / n as f32 * TAU;
                    let wob = 1.0 + 0.05 * (3.0 * a + t * 2.4).sin() + 0.025 * (5.0 * a - t * 3.1).sin();
                    let squash = if a.sin() > 0.0 { 0.94 } else { 1.04 };
                    pos2(c.x + r * s * wob * a.cos() * 1.06, c.y + r * s * wob * a.sin() * squash)
                })
                .collect();
            p.add(Shape::convex_polygon(pts, body, Stroke::NONE));
            p.circle_filled(c + vec2(-r * 0.4, -r * 0.44), r * 0.16, hi.gamma_multiply(0.7));
            eye_y = c.y - r * 0.08;
            eye_dx = r * 0.32;
        }
        3 => {
            // cat: round head, ears that twitch now and then, whiskers
            let twitch = if (t * 0.7).sin() > 0.96 { 0.16 } else { 0.0 };
            for side in [-1.0f32, 1.0] {
                let tilt = if side > 0.0 { twitch } else { 0.0 };
                let a = c + vec2(side * r * 0.82, -r * 0.3);
                let b = c + vec2(side * r * 0.16, -r * 0.9);
                let tip = c + vec2(side * r * (0.84 + tilt), -r * (1.3 - tilt));
                p.add(Shape::convex_polygon(vec![a, tip, b], body, Stroke::NONE));
                let k = 0.28;
                let m = pos2((a.x + b.x + tip.x) / 3.0, (a.y + b.y + tip.y) / 3.0);
                let inner: Vec<Pos2> = [a, tip, b].iter().map(|q| *q + (m - *q) * k * 1.6).collect();
                p.add(Shape::convex_polygon(inner, light(CORAL, 0.45), Stroke::NONE));
            }
            p.add(Shape::convex_polygon(ring(c, r * s, r * 0.92 * s, 44), body, Stroke::NONE));
            p.circle_filled(c + vec2(-r * 0.38, -r * 0.4), r * 0.13, hi.gamma_multiply(0.6));
            for side in [-1.0f32, 1.0] {
                for k in [-1.0f32, 1.0] {
                    let a = c + vec2(side * r * 0.46, r * 0.24);
                    p.line_segment([a, a + vec2(side * r * 0.48, k * r * 0.1)], Stroke::new(r * 0.035, shade));
                }
            }
            p.add(Shape::convex_polygon(vec![c + vec2(-r * 0.08, r * 0.12), c + vec2(r * 0.08, r * 0.12), c + vec2(0.0, r * 0.21)], light(CORAL, 0.15), Stroke::NONE));
            eye_y = c.y - r * 0.1;
            eye_dx = r * 0.34;
        }
        4 => {
            // ghost: a dome with a wavy hem
            let w = r * 1.84 * s;
            let top = c + vec2(0.0, -r * 0.1);
            let bottom = c.y + r * 0.8;
            p.add(Shape::convex_polygon(arc(top, w / 2.0, PI, TAU, 28), body, Stroke::NONE));
            p.rect_filled(Rect::from_min_max(pos2(c.x - w / 2.0, top.y - 0.5), pos2(c.x + w / 2.0, bottom)), 0.0, body);
            let n = 4;
            for i in 0..n {
                let x = c.x - w / 2.0 + w * (i as f32 + 0.5) / n as f32;
                let y = bottom + (t * 4.0 + i as f32 * 1.6).sin() * r * 0.05;
                p.circle_filled(pos2(x, y), w / n as f32 * 0.5, body);
            }
            p.circle_filled(c + vec2(-r * 0.38, -r * 0.5), r * 0.13, hi.gamma_multiply(0.6));
            eye_y = c.y - r * 0.12;
            eye_dx = r * 0.3;
        }
        _ => {
            // orb: a shiny ball
            p.add(Shape::convex_polygon(ring(c, r * s, r * s, 48), body, Stroke::NONE));
            p.add(Shape::convex_polygon(ring(c + vec2(r * 0.12, r * 0.16), r * 0.8 * s, r * 0.76 * s, 40), shade.gamma_multiply(0.35), Stroke::NONE));
            p.add(Shape::convex_polygon(ring(c + vec2(-r * 0.38, -r * 0.44), r * 0.22, r * 0.14, 20), hi.gamma_multiply(0.85), Stroke::NONE));
            eye_y = c.y - r * 0.06;
            eye_dx = r * 0.32;
        }
    }

    // eyes
    let look = if busy { (t * 2.6).sin() * r * 0.09 } else { (t * 0.5).sin() * r * 0.04 };
    let blink = ((t * 0.9 + seed * 3.0) % 4.2) < 0.13;
    let bot = style == 1;
    let shut = blink || mood == Mood::Waiting;
    for side in [-1.0f32, 1.0] {
        let e = pos2(c.x + side * eye_dx, eye_y);
        match mood {
            Mood::Done => {
                let col = if bot { Color32::from_rgb(120, 240, 200) } else { ink };
                p.add(Shape::line(arc(e + vec2(0.0, r * 0.07), r * 0.13, PI * 1.12, PI * 1.88, 8), Stroke::new(r * 0.08, col)));
            }
            Mood::Error => {
                let col = if bot { light(RED, 0.3) } else { ink };
                let d = r * 0.09;
                p.line_segment([e + vec2(-d, -d), e + vec2(d, d)], Stroke::new(r * 0.07, col));
                p.line_segment([e + vec2(-d, d), e + vec2(d, -d)], Stroke::new(r * 0.07, col));
            }
            _ if bot => {
                let col = if busy { Color32::from_rgb(120, 240, 200) } else { Color32::from_rgb(150, 210, 255) };
                let h = if shut { r * 0.04 } else { r * 0.16 };
                p.rect_filled(Rect::from_center_size(e + vec2(look, 0.0), vec2(r * 0.18, h)), r * 0.05, col);
            }
            _ if style == 4 => {
                let h = if shut { r * 0.04 } else { r * 0.19 };
                p.add(Shape::convex_polygon(ring(e + vec2(look, 0.0), r * 0.1, h, 16), ink, Stroke::NONE));
            }
            _ if shut => {
                p.line_segment([e + vec2(-r * 0.12, 0.0), e + vec2(r * 0.12, 0.0)], Stroke::new(r * 0.07, ink));
            }
            _ => {
                p.circle_filled(e, r * 0.19, Color32::WHITE);
                p.circle_filled(e + vec2(look, r * 0.02), r * 0.1, ink);
                p.circle_filled(e + vec2(look - r * 0.03, -r * 0.03), r * 0.03, Color32::WHITE);
            }
        }
    }

    // mouth
    let m = pos2(c.x, eye_y + r * if bot { 0.44 } else { 0.36 });
    let mcol = if bot { light(body, 0.55) } else { ink };
    match mood {
        Mood::Done => {
            p.add(Shape::line(arc(m + vec2(0.0, -r * 0.1), r * 0.2, PI * 0.15, PI * 0.85, 10), Stroke::new(r * 0.07, mcol)));
        }
        Mood::Error => {
            p.add(Shape::line(arc(m + vec2(0.0, r * 0.12), r * 0.16, PI * 1.2, PI * 1.8, 8), Stroke::new(r * 0.07, mcol)));
        }
        Mood::Busy => {
            let o = 0.04 + 0.04 * (t * 9.0).sin().abs();
            p.add(Shape::convex_polygon(ring(m, r * 0.08, r * o, 12), mcol, Stroke::NONE));
        }
        _ if style == 3 => {}
        _ => {
            p.add(Shape::line(arc(m + vec2(0.0, -r * 0.08), r * 0.12, PI * 0.25, PI * 0.75, 8), Stroke::new(r * 0.06, mcol)));
        }
    }

    // around the icon
    let home = c - vec2(0.0, bob + float);
    match mood {
        Mood::Busy => {
            let a0 = t * 4.0;
            let rr = r * 1.34;
            p.add(Shape::line(arc(home, rr, a0, a0 + 1.9, 18), Stroke::new(r * 0.1, GOLD)));
            p.add(Shape::line(arc(home, rr, a0 + PI, a0 + PI + 0.7, 8), Stroke::new(r * 0.1, GOLD.gamma_multiply(0.45))));
        }
        Mood::Waiting => {
            for i in 0..3 {
                let k = ((t * 2.0 - i as f32 * 0.35).sin() * 0.5 + 0.5).powi(2);
                p.circle_filled(home + vec2(r * (0.7 + i as f32 * 0.26), -r * (1.15 + k * 0.12)), r * 0.08, AMBER.gamma_multiply(0.5 + 0.5 * k));
            }
        }
        Mood::Done | Mood::Error => {
            let b = home + vec2(r * 0.88, r * 0.74);
            p.circle_filled(b, r * 0.32, if mood == Mood::Done { GREEN } else { RED });
            p.circle_stroke(b, r * 0.32, Stroke::new(r * 0.06, Color32::WHITE));
            if mood == Mood::Done {
                p.add(Shape::line(vec![b + vec2(-r * 0.13, 0.0), b + vec2(-r * 0.03, r * 0.1), b + vec2(r * 0.14, -r * 0.1)], Stroke::new(r * 0.07, Color32::WHITE)));
            } else {
                p.line_segment([b + vec2(0.0, -r * 0.15), b + vec2(0.0, r * 0.04)], Stroke::new(r * 0.08, Color32::WHITE));
                p.circle_filled(b + vec2(0.0, r * 0.14), r * 0.045, Color32::WHITE);
            }
        }
        Mood::Idle => {}
    }
}

/// A small crown for managers, its base centred on `c`.
pub fn crown(p: &Painter, c: Pos2, r: f32) {
    let (w, h) = (r * 0.9, r * 0.42);
    let y = c.y;
    let pts = [
        pos2(c.x - w / 2.0, y),
        pos2(c.x - w / 2.0, y - h * 0.75),
        pos2(c.x - w / 4.0, y - h * 0.3),
        pos2(c.x, y - h),
        pos2(c.x + w / 4.0, y - h * 0.3),
        pos2(c.x + w / 2.0, y - h * 0.75),
        pos2(c.x + w / 2.0, y),
    ];
    let mid = pos2(c.x, y);
    p.add(Shape::convex_polygon(vec![pts[0], pts[1], pts[2], mid], GOLD, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![mid, pts[2], pts[3], pts[4]], GOLD, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![mid, pts[4], pts[5], pts[6]], GOLD, Stroke::NONE));
    p.add(Shape::line(pts.to_vec(), Stroke::new(r * 0.05, dark(GOLD, 0.7))));
}
