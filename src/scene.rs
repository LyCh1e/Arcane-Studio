//! The office floor plan, drawn top-down with egui's painter on a 1000x620 virtual canvas.
//!
//! Layout: a work area with eight desks on the left, a corridor, and on the right a
//! meeting room, a recreation room and a rest area. People are drawn front-facing.
//! A door at the bottom of the corridor leads to connected offices.

use eframe::egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind,
    TextureId, Vec2, pos2, vec2,
};

pub const W: f32 = 1000.0;
pub const H: f32 = 620.0;
/// The server room sits above the work area, at negative y, so the office keeps its coordinates.
pub const TOP: f32 = -160.0;
/// Door from the work area up into the server room.
const SR_DOOR: f32 = 400.0;
const COLS: [f32; 4] = [78.5, 219.5, 360.5, 501.5];
const ROWS: [f32; 2] = [196.0, 462.0];
const AISLE: f32 = 335.0;
const HALL: f32 = 600.0;
/// Where paper planes leave for, and arrive from, connected offices.
const DOOR: (f32, f32) = (600.0, 596.0);
/// Scale of a person relative to the base drawing.
pub const S: f32 = 0.62;
/// Walking speed in canvas units per second.
pub const SPEED: f32 = 230.0;

// startup palette, with the brand's purple and gold
pub const BG: Color32 = Color32::from_rgb(243, 240, 234);
pub const INK: Color32 = Color32::from_rgb(31, 27, 46);
pub const MUTED: Color32 = Color32::from_rgb(108, 104, 124);
pub const BRAND: Color32 = Color32::from_rgb(45, 18, 78);
pub const PRIMARY: Color32 = Color32::from_rgb(98, 58, 184);
pub const GOLD: Color32 = Color32::from_rgb(214, 168, 52);
pub const CORAL: Color32 = Color32::from_rgb(240, 96, 77);
pub const TEAL: Color32 = Color32::from_rgb(13, 148, 136);
pub const AMBER: Color32 = Color32::from_rgb(214, 140, 20);
pub const GREEN: Color32 = Color32::from_rgb(34, 160, 100);
pub const RED: Color32 = Color32::from_rgb(220, 60, 70);
pub const ACCENTS: [Color32; 4] = [PRIMARY, CORAL, TEAL, GOLD];

const WOOD: Color32 = Color32::from_rgb(232, 214, 186);
const OAK: Color32 = Color32::from_rgb(222, 190, 146);
const WALNUT: Color32 = Color32::from_rgb(160, 112, 72);
const WALL: Color32 = Color32::from_rgb(64, 58, 84);
const WALL_HI: Color32 = Color32::from_rgb(112, 104, 138);
const GLASS: Color32 = Color32::from_rgb(170, 206, 232);
const DESK_EDGE: Color32 = Color32::from_rgb(178, 146, 104);
const CHAIR: Color32 = Color32::from_rgb(66, 64, 88);
const LEAF: Color32 = Color32::from_rgb(70, 146, 90);
const LEAF2: Color32 = Color32::from_rgb(108, 178, 104);
const POT: Color32 = Color32::from_rgb(204, 116, 80);
const STEEL: Color32 = Color32::from_rgb(200, 204, 214);
const SERVER: Color32 = Color32::from_rgb(64, 132, 230);
/// Windows in the work area's left wall (y ranges).
const LEFT_WINDOWS: [(f32, f32); 4] = [(96.0, 190.0), (222.0, 300.0), (392.0, 470.0), (500.0, 560.0)];

pub fn seat(i: usize) -> (f32, f32) {
    (COLS[i % 4], ROWS[(i / 4).min(1)])
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn a(c: Color32, k: f32) -> Color32 {
    c.gamma_multiply(k)
}

pub fn dark(c: Color32, k: f32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
}

pub fn light(c: Color32, k: f32) -> Color32 {
    let f = |v: u8| (v as f32 + (255.0 - v as f32) * k) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

fn vary(c: Color32, h: f32, amt: f32) -> Color32 {
    let d = (h - 0.5) * amt;
    let f = |v: u8| (v as f32 * (1.0 + d)).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semi".into()))
}

/// Maps virtual canvas coordinates to the screen.
#[derive(Clone, Copy)]
pub struct Map {
    pub o: Pos2,
    pub k: f32,
}

impl Map {
    pub fn fit(rect: Rect, w: f32, h: f32) -> Map {
        let k = (rect.width() / w).min(rect.height() / h);
        let o = rect.center() - vec2(w * k / 2.0, h * k / 2.0);
        Map { o, k }
    }
    /// The same mapping with the drawing moved by (dx, dy) canvas units.
    pub fn shifted(&self, dx: f32, dy: f32) -> Map {
        Map { o: self.o + vec2(dx * self.k, dy * self.k), k: self.k }
    }
    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x * self.k, y * self.k)
    }
    pub fn r(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_two_pos(self.p(x0, y0), self.p(x1, y1))
    }
    pub fn to_virtual(&self, p: Pos2) -> (f32, f32) {
        ((p.x - self.o.x) / self.k, (p.y - self.o.y) / self.k)
    }
}

fn cr(m: &Map, r: f32) -> CornerRadius {
    CornerRadius::same((r * m.k).clamp(0.0, 255.0) as u8)
}

fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..40)
        .map(|i| {
            let t = i as f32 / 40.0 * std::f32::consts::TAU;
            c + vec2(t.cos() * rx, t.sin() * ry)
        })
        .collect()
}

// ---------------- drawing helpers ----------------

/// Soft drop shadow under a rounded rect (screen space).
fn shadow(p: &Painter, r: Rect, rad: f32, k: f32, strength: f32) {
    for (grow, al) in [(4.0, 8.0), (2.0, 12.0), (0.5, 16.0)] {
        let rr = r.translate(vec2(0.0, 3.0 * k)).expand(grow * k);
        p.rect_filled(rr, CornerRadius::same((rad + grow * k).min(255.0) as u8), Color32::from_black_alpha((al * strength) as u8));
    }
}

/// Rounded rect with a soft top highlight and a darker bottom edge: reads as a raised object.
fn block(p: &Painter, r: Rect, rad: f32, fill: Color32, k: f32) {
    let cr = CornerRadius::same(rad.min(255.0) as u8);
    p.rect_filled(r, cr, dark(fill, 0.82));
    let top = Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - (2.5 * k).max(1.0)));
    p.rect_filled(top, cr, fill);
    let hi = Rect::from_min_max(r.min + vec2(rad * 0.6, 1.2 * k), pos2(r.max.x - rad * 0.6, r.min.y + 2.4 * k));
    if hi.width() > 0.0 {
        p.rect_filled(hi, CornerRadius::same((1.2 * k) as u8), a(Color32::WHITE, 0.35));
    }
}

fn vgrad(p: &Painter, r: Rect, top: Color32, bot: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.left_bottom(), bot);
    m.colored_vertex(r.right_bottom(), bot);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    p.add(Shape::mesh(m));
}

fn hgrad(p: &Painter, r: Rect, left: Color32, right: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), left);
    m.colored_vertex(r.right_top(), right);
    m.colored_vertex(r.left_bottom(), left);
    m.colored_vertex(r.right_bottom(), right);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    p.add(Shape::mesh(m));
}

/// Radial glow made of fading rings.
fn glow(p: &Painter, c: Pos2, r: f32, col: Color32, strength: f32) {
    for i in 0..8 {
        let f = 1.0 - i as f32 / 8.0;
        p.circle_filled(c, r * f, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (10.0 * strength) as u8));
    }
}

/// A pointed leaf from `base` in direction `ang`.
fn leaf(p: &Painter, base: Pos2, ang: f32, len: f32, wid: f32, col: Color32) {
    let d = vec2(ang.cos(), ang.sin());
    let n = vec2(-d.y, d.x);
    let pts = vec![base, base + d * len * 0.35 + n * wid, base + d * len * 0.7 + n * wid * 0.7, base + d * len, base + d * len * 0.7 - n * wid * 0.7, base + d * len * 0.35 - n * wid];
    p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    p.line_segment([base, base + d * len * 0.85], Stroke::new((wid * 0.18).max(0.6), a(dark(col, 0.7), 0.7)));
}

// ---------------- places and routes ----------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Whiteboard,
    Meeting,
    Library,
    Coffee,
    PingPong,
    Arcade,
    Sofa,
    Beanbag,
    /// The console in the server room, where agents search the second brain.
    Server,
}

pub const BREAKS: [Place; 5] = [Place::Coffee, Place::PingPong, Place::Arcade, Place::Sofa, Place::Beanbag];

impl Place {
    /// Feet position for standing places, hip position for seated ones.
    pub fn xy(self) -> (f32, f32) {
        match self {
            Place::Whiteboard => (705.0, 140.0),
            Place::Meeting => (955.0, 200.0),
            Place::Library => (880.0, 548.0),
            Place::Coffee => (918.0, 312.0),
            Place::PingPong => (800.0, 404.0),
            Place::Arcade => (675.0, 366.0),
            Place::Sofa => (712.0, 492.0),
            Place::Beanbag => (955.0, 586.0),
            Place::Server => (470.0, -16.0),
        }
    }
    pub fn seated(self) -> bool {
        matches!(self, Place::Sofa | Place::Beanbag)
    }
    pub fn label(self) -> &'static str {
        match self {
            Place::Whiteboard => "Sketching on the whiteboard",
            Place::Meeting => "Planning in the meeting room",
            Place::Library => "Reading up in the library",
            Place::Coffee => "Coffee break",
            Place::PingPong => "Ping pong break",
            Place::Arcade => "Arcade break",
            Place::Sofa => "Resting on the sofa",
            Place::Beanbag => "Chilling on a beanbag",
            Place::Server => "Searching the second brain",
        }
    }
    fn door_y(self) -> f32 {
        match self {
            Place::Whiteboard | Place::Meeting | Place::Server => 205.0,
            Place::Coffee | Place::PingPong | Place::Arcade => AISLE,
            _ => 495.0,
        }
    }
}

/// Walking route from a desk to a place, as a polyline of feet positions.
pub fn route(slot: usize, place: Place, jitter: f32) -> Vec<(f32, f32)> {
    let (x, y) = seat(slot);
    let (px, py) = place.xy();
    let dy = place.door_y();
    if place == Place::Server {
        // up between the desks and through the door in the work area's top wall
        return vec![(x, y - 4.0), (x + 70.0, y - 4.0), (x + 70.0, 112.0), (SR_DOOR, 112.0), (SR_DOOR, -14.0), (px + jitter * 0.6, py)];
    }
    vec![(x, y - 4.0), (x + 70.0, y - 4.0), (x + 70.0, AISLE), (HALL, AISLE), (HALL, dy), (650.0, dy), (px + jitter, py)]
}

pub fn route_len(r: &[(f32, f32)]) -> f32 {
    r.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum()
}

/// Point at fraction `k` (0..1) of the route's length.
pub fn route_at(r: &[(f32, f32)], k: f32) -> (f32, f32) {
    let mut d = route_len(r) * k.clamp(0.0, 1.0);
    for w in r.windows(2) {
        let l = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        if d <= l && l > 0.0 {
            let f = d / l;
            return (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
        }
        d -= l;
    }
    *r.last().unwrap_or(&(0.0, 0.0))
}

// ---------------- actors ----------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    Read,
    Walk,
    Research,
    Present,
    Think,
    Type,
    Done,
    Error,
    Stretch,
    Look,
    Rest,
    Play,
    Sip,
}

pub struct Look {
    pub shirt: Color32,
    pub skin: Color32,
    pub hair: u8,
    pub hair_c: Color32,
    pub glasses: bool,
}

pub struct Actor {
    pub slot: usize,
    pub name: String,
    pub look: Look,
    pub act: Act,
    /// Seconds since `act` began.
    pub tt: f32,
    /// Position when away from the desk (feet, or hip when seated).
    pub away: Option<(f32, f32)>,
    /// Where they are going or are; decides seating and props.
    pub place: Option<Place>,
    pub bubble: Option<String>,
    pub selected: bool,
    pub skill_cols: Vec<Color32>,
    pub manager: bool,
}

/// Either end of a paper plane's flight.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    Desk(usize),
    /// The door to connected offices.
    Door,
}

pub struct Packet {
    pub from: End,
    pub to: End,
    pub k: f32,
    pub col: Color32,
}

/// What the floor shows about the office itself.
pub struct OfficeView<'a> {
    pub name: &'a str,
    pub accent: Color32,
    /// Names of connected offices.
    pub links: &'a [String],
    pub logo: Option<TextureId>,
    /// The connected second brain: its name and how many notes it has.
    pub brain: Option<(&'a str, usize)>,
    /// True while the second brain is being read.
    pub brain_loading: bool,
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

fn sits(ac: &Actor) -> bool {
    ac.away.is_some() && ac.act != Act::Walk && ac.place.map(|p| p.seated()).unwrap_or(false)
}

/// Draws the whole office. Returns the canvas mapping for hit tests.
pub fn draw(p: &Painter, rect: Rect, t: f64, actors: &[Actor], packets: &[Packet], drop_slot: Option<usize>, office: &OfficeView) -> Map {
    p.rect_filled(rect, 0.0, BG);
    let m = fit(rect);
    let at = |pl: Place| actors.iter().any(|ac| ac.place == Some(pl) && ac.away.is_some() && ac.act != Act::Walk);
    let accent = office.accent;
    floors(p, &m, accent, t);
    work_area(p, &m, office);
    meeting_room(p, &m, t, at(Place::Whiteboard), at(Place::Meeting));
    rec_room(p, &m, t, at(Place::PingPong), at(Place::Arcade), at(Place::Coffee));
    rest_area(p, &m, accent, t);
    server_room(p, &m, t, office, at(Place::Server));
    walls(p, &m);
    link_door(p, &m, office.links, t, packets.iter().any(|pk| pk.from == End::Door || pk.to == End::Door));
    labels(p, &m);
    for i in 0..8 {
        let (x, y) = seat(i);
        let actor = actors.iter().find(|a| a.slot == i);
        let cell = m.r(x - 66.0, y - 74.0, x + 66.0, y + 78.0);
        if actor.map(|a| a.selected).unwrap_or(false) {
            p.rect_filled(cell, cr(&m, 14.0), a(accent, 0.12));
            p.rect_stroke(cell, cr(&m, 14.0), Stroke::new(2.0, accent), StrokeKind::Inside);
        }
        if drop_slot == Some(i) {
            p.rect_filled(cell, cr(&m, 14.0), a(GOLD, 0.16));
            p.rect_stroke(cell, cr(&m, 14.0), Stroke::new(2.5, GOLD), StrokeKind::Inside);
        }
        let seated = actor.filter(|a| a.away.is_none());
        chair(p, &m, x, y, seated.is_some(), actor.map(|a| a.look.shirt));
        if let Some(ac) = seated {
            person(p, &m, x, y, S, ac, t);
        }
        desk(p, &m, i, actor, t);
    }
    let mut away: Vec<&Actor> = actors.iter().filter(|a| a.away.is_some()).collect();
    away.sort_by(|a, b| a.away.unwrap().1.total_cmp(&b.away.unwrap().1));
    for ac in &away {
        let (fx, fy) = ac.away.unwrap();
        if sits(ac) {
            person(p, &m, fx, fy, S, ac, t);
        } else {
            person(p, &m, fx, fy - 32.0 * S, S, ac, t);
        }
    }
    for pk in packets {
        packet(p, &m, pk);
    }
    // overlays last so nothing hides them
    for ac in actors {
        let (x, y) = match ac.away {
            Some((fx, fy)) if sits(ac) => (fx, fy),
            Some((fx, fy)) => (fx, fy - 32.0 * S),
            None => seat(ac.slot),
        };
        overlays(p, &m, x, y, S, ac, t);
    }
    m
}

/// The screen mapping for the whole floor, server room included.
pub fn fit(rect: Rect) -> Map {
    Map::fit(rect.shrink(10.0), W, H - TOP).shifted(0.0, -TOP)
}

/// Whether a screen position is inside the server room.
pub fn in_server(m: &Map, pos: Pos2) -> bool {
    let (x, y) = m.to_virtual(pos);
    (10.0..570.0).contains(&x) && (TOP + 8.0..6.0).contains(&y)
}

pub fn slot_at(m: &Map, pos: Pos2) -> Option<usize> {
    let (vx, vy) = m.to_virtual(pos);
    (0..8).find(|&i| {
        let (x, y) = seat(i);
        (vx - x).abs() < 66.0 && vy > y - 74.0 && vy < y + 78.0
    })
}

// ---------------- floors and walls ----------------

fn floors(p: &Painter, m: &Map, accent: Color32, t: f64) {
    let k = m.k;
    p.rect_filled(m.r(14.0, 18.0, 1000.0, 622.0), cr(m, 10.0), Color32::from_black_alpha(30));
    p.rect_filled(m.r(14.0, TOP + 14.0, 578.0, 20.0), cr(m, 10.0), Color32::from_black_alpha(30));
    // work area: oak planks, each a slightly different tone, with grain
    let mut y = 8.0;
    let mut row = 0u32;
    while y < 612.0 {
        let y1 = (y + 22.0_f32).min(612.0);
        let off = if row % 2 == 0 { 0.0 } else { 64.0 };
        let mut x: f32 = 8.0 - off;
        let mut col = 0u32;
        while x < 572.0 {
            let x0 = x.max(8.0);
            let x1 = (x + 128.0).min(572.0);
            let h = hash(row * 31 + col * 7 + 3);
            p.rect_filled(m.r(x0, y, x1, y1), 0.0, vary(WOOD, h, 0.07));
            for g in 0..2 {
                let gy = y + 6.0 + g as f32 * 8.0 + hash(row * 13 + col + g) * 4.0;
                let pts: Vec<Pos2> = (0..=6).map(|i| m.p(x0 + (x1 - x0) * i as f32 / 6.0, gy + ((i as f32 + h * 6.0) * 1.3).sin() * 1.2)).collect();
                p.add(Shape::line(pts, Stroke::new(0.8 * k, Color32::from_rgba_unmultiplied(150, 110, 70, 26))));
            }
            p.line_segment([m.p(x1, y), m.p(x1, y1)], Stroke::new(1.0 * k, Color32::from_rgba_unmultiplied(140, 100, 60, 50)));
            x += 128.0;
            col += 1;
        }
        p.line_segment([m.p(8.0, y1), m.p(572.0, y1)], Stroke::new(1.0 * k, Color32::from_rgba_unmultiplied(140, 100, 60, 45)));
        y += 22.0;
        row += 1;
    }
    // area rugs under the desk rows
    for (y0, y1) in [(118.0, 282.0), (386.0, 548.0)] {
        let r = m.r(16.0, y0, 564.0, y1);
        p.rect_filled(r, cr(m, 10.0), a(light(accent, 0.8), 0.32));
        p.rect_stroke(r.shrink(5.0 * k), cr(m, 7.0), Stroke::new(1.2 * k, a(light(accent, 0.55), 0.4)), StrokeKind::Inside);
    }
    // sunlight through the windows
    let sway = ((t * 0.15).sin() * 4.0) as f32;
    for (y0, y1) in LEFT_WINDOWS {
        let pts = vec![m.p(10.0, y0), m.p(10.0, y1), m.p(130.0, y1 + 40.0 + sway), m.p(130.0, y0 + 40.0 + sway)];
        p.add(Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(255, 250, 225, 34), Stroke::NONE));
    }
    // corridor: tiles and a runner
    p.rect_filled(m.r(572.0, 8.0, 628.0, 612.0), 0.0, Color32::from_rgb(226, 224, 220));
    let mut ty = 8.0;
    let mut i = 0u32;
    while ty < 612.0 {
        for (tx0, tx1) in [(572.0, 600.0), (600.0, 628.0)] {
            p.rect_filled(m.r(tx0, ty, tx1, ty + 28.0), 0.0, vary(Color32::from_rgb(228, 226, 222), hash(i), 0.05));
            p.rect_stroke(m.r(tx0, ty, tx1, ty + 28.0), 0.0, Stroke::new(0.8 * k, Color32::from_rgba_unmultiplied(150, 145, 140, 50)), StrokeKind::Inside);
            i += 1;
        }
        ty += 28.0;
    }
    let runner = m.r(586.0, 24.0, 614.0, 580.0);
    p.rect_filled(runner, cr(m, 3.0), light(accent, 0.55));
    p.rect_stroke(runner.shrink(2.5 * k), cr(m, 2.0), Stroke::new(1.0 * k, light(accent, 0.85)), StrokeKind::Inside);
    let mut ry = 34.0;
    while ry < 572.0 {
        p.line_segment([m.p(591.0, ry), m.p(609.0, ry)], Stroke::new(0.8 * k, a(light(accent, 0.85), 0.6)));
        ry += 14.0;
    }
    // meeting room carpet with a fine dot pattern
    p.rect_filled(m.r(628.0, 8.0, 992.0, 250.0), 0.0, Color32::from_rgb(218, 216, 236));
    let dot = Color32::from_rgba_unmultiplied(120, 110, 170, 40);
    let mut dy = 18.0;
    while dy < 248.0 {
        let mut dx = 638.0 + if (dy as i32 / 12) % 2 == 0 { 0.0 } else { 6.0 };
        while dx < 990.0 {
            p.circle_filled(m.p(dx, dy), 0.9 * k, dot);
            dx += 12.0;
        }
        dy += 12.0;
    }
    // recreation: checker tiles
    let mut yy = 250.0;
    let mut r = 0;
    while yy < 430.0 {
        let mut xx = 628.0;
        let mut c = 0;
        while xx < 992.0 {
            let tone = if (r + c) % 2 == 0 { Color32::from_rgb(212, 236, 224) } else { Color32::from_rgb(198, 228, 212) };
            p.rect_filled(m.r(xx, yy, (xx + 30.0_f32).min(992.0), (yy + 30.0_f32).min(430.0)), 0.0, tone);
            xx += 30.0;
            c += 1;
        }
        yy += 30.0;
        r += 1;
    }
    // rest area: soft carpet with faint stripes and a patterned rug
    p.rect_filled(m.r(628.0, 430.0, 992.0, 612.0), 0.0, Color32::from_rgb(240, 228, 214));
    let mut sx = 632.0;
    while sx < 992.0 {
        p.line_segment([m.p(sx, 432.0), m.p(sx, 610.0)], Stroke::new(1.0 * k, Color32::from_rgba_unmultiplied(190, 160, 130, 26)));
        sx += 8.0;
    }
    let c = m.p(800.0, 530.0);
    for i in 0..16 {
        let ang = i as f32 / 16.0 * std::f32::consts::TAU;
        let e = c + vec2(ang.cos() * 130.0 * k, ang.sin() * 56.0 * k);
        p.line_segment([e, e + vec2(ang.cos(), ang.sin()) * 5.0 * k], Stroke::new(1.5 * k, light(accent, 0.45)));
    }
    p.add(Shape::convex_polygon(ellipse(c, 128.0 * k, 54.0 * k), light(accent, 0.7), Stroke::new(3.0 * k, light(accent, 0.45))));
    p.add(Shape::convex_polygon(ellipse(c, 104.0 * k, 42.0 * k), light(accent, 0.8), Stroke::new(1.5 * k, light(accent, 0.5))));
    p.add(Shape::closed_line(ellipse(c, 78.0 * k, 30.0 * k), Stroke::new(1.0 * k, light(accent, 0.45))));
    for i in 0..12 {
        let ang = i as f32 / 12.0 * std::f32::consts::TAU;
        p.circle_filled(c + vec2(ang.cos() * 91.0 * k, ang.sin() * 36.0 * k), 2.0 * k, light(accent, 0.4));
    }
    // soft shadow along the inside of walls
    for (x0, y0, x1, y1) in [(8.0, 8.0, 572.0, 20.0), (628.0, 8.0, 992.0, 18.0), (628.0, 250.0, 992.0, 258.0), (628.0, 430.0, 992.0, 440.0)] {
        vgrad(p, m.r(x0, y0, x1, y1), Color32::from_black_alpha(30), Color32::TRANSPARENT);
    }
    for (x0, y0, x1, y1) in [(8.0, 8.0, 18.0, 612.0), (628.0, 8.0, 636.0, 612.0)] {
        hgrad(p, m.r(x0, y0, x1, y1), Color32::from_black_alpha(24), Color32::TRANSPARENT);
    }
}

fn walls(p: &Painter, m: &Map) {
    let k = m.k;
    let wall = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.line_segment([m.p(x0, y0), m.p(x1, y1)], Stroke::new(7.5 * k, WALL));
        p.line_segment([m.p(x0, y0), m.p(x1, y1)], Stroke::new(1.6 * k, WALL_HI));
    };
    let glass = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.line_segment([m.p(x0, y0), m.p(x1, y1)], Stroke::new(6.5 * k, Color32::from_rgb(214, 220, 230)));
        p.line_segment([m.p(x0, y0), m.p(x1, y1)], Stroke::new(4.0 * k, GLASS));
        p.line_segment([m.p(x0, y0), m.p(x1, y1)], Stroke::new(1.0 * k, a(Color32::WHITE, 0.9)));
        // mullions
        let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        let n = (len / 34.0).floor() as i32;
        for i in 1..n.max(1) {
            let f = i as f32 / n as f32;
            let (x, y) = (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f);
            let along = vec2(x1 - x0, y1 - y0) / len.max(1.0);
            let c = m.p(x, y);
            p.line_segment([c - along * 1.2 * k, c + along * 1.2 * k], Stroke::new(6.5 * k, Color32::from_rgb(196, 202, 214)));
        }
    };
    p.rect_stroke(m.r(8.0, 8.0, 992.0, 612.0), cr(m, 4.0), Stroke::new(8.5 * k, WALL), StrokeKind::Middle);
    p.rect_stroke(m.r(8.0, 8.0, 992.0, 612.0), cr(m, 4.0), Stroke::new(1.6 * k, WALL_HI), StrokeKind::Middle);
    for (y0, y1) in LEFT_WINDOWS {
        glass(8.0, y0, 8.0, y1);
    }
    for (y0, y1) in [(40.0, 100.0), (130.0, 220.0), (450.0, 520.0), (540.0, 590.0)] {
        glass(992.0, y0, 992.0, y1);
    }
    // the server room above the work area, with a door between them
    p.rect_stroke(m.r(8.0, TOP + 8.0, 572.0, 8.0), cr(m, 4.0), Stroke::new(8.5 * k, WALL), StrokeKind::Middle);
    p.rect_stroke(m.r(8.0, TOP + 8.0, 572.0, 8.0), cr(m, 4.0), Stroke::new(1.6 * k, WALL_HI), StrokeKind::Middle);
    let (d0, d1) = (SR_DOOR - 20.0, SR_DOOR + 20.0);
    p.line_segment([m.p(d0 + 2.0, 8.0), m.p(d1 - 2.0, 8.0)], Stroke::new(10.0 * k, Color32::from_rgb(214, 218, 226)));
    for x in [d0, d1] {
        p.circle_filled(m.p(x, 8.0), 4.0 * k, WALL);
    }
    p.line_segment([m.p(d1, 8.0), m.p(d1 - 22.0, -12.0)], Stroke::new(2.5 * k, Color32::from_rgb(150, 156, 172)));
    p.add(Shape::dashed_line(&[m.p(d1 - 22.0, -12.0), m.p(d0, 6.0)], Stroke::new(0.8 * k, a(WALL, 0.4)), 2.0 * k, 2.0 * k));
    wall(572.0, 8.0, 572.0, 285.0);
    wall(572.0, 385.0, 572.0, 612.0);
    glass(628.0, 8.0, 628.0, 180.0);
    glass(628.0, 230.0, 628.0, 250.0);
    glass(628.0, 250.0, 992.0, 250.0);
    wall(628.0, 250.0, 628.0, 290.0);
    wall(628.0, 410.0, 628.0, 430.0);
    wall(628.0, 430.0, 992.0, 430.0);
    wall(628.0, 430.0, 628.0, 470.0);
    wall(628.0, 520.0, 628.0, 612.0);
    for (x, y) in [(572.0, 285.0), (572.0, 385.0), (628.0, 290.0), (628.0, 410.0), (628.0, 470.0), (628.0, 520.0)] {
        p.circle_filled(m.p(x, y), 4.0 * k, WALL);
    }
    // open doors: thin door leaves swung against the wall
    for (x, y0, y1) in [(628.0, 180.0, 205.0), (628.0, 470.0, 495.0)] {
        p.line_segment([m.p(x, y0), m.p(x + 22.0, y1 - 2.0)], Stroke::new(2.5 * k, Color32::from_rgb(190, 160, 120)));
        p.add(Shape::dashed_line(&[m.p(x + 22.0, y1 - 2.0), m.p(x, y1 + 20.0)], Stroke::new(0.8 * k, a(WALL, 0.4)), 2.0 * k, 2.0 * k));
    }
}

/// The door to connected offices at the bottom of the corridor.
fn link_door(p: &Painter, m: &Map, links: &[String], t: f64, active: bool) {
    let k = m.k;
    let t = t as f32;
    let linked = !links.is_empty();
    // door mat
    p.rect_filled(m.r(582.0, 586.0, 618.0, 606.0), cr(m, 2.0), Color32::from_rgb(90, 84, 110));
    for i in 0..5 {
        let x = 586.0 + i as f32 * 7.0;
        p.line_segment([m.p(x, 589.0), m.p(x, 603.0)], Stroke::new(0.8 * k, a(Color32::WHITE, 0.25)));
    }
    // sliding glass doors in the outer wall
    let open = if active { 9.0 + (t * 2.0).sin().abs() * 3.0 } else if linked { 3.0 } else { 0.0 };
    p.line_segment([m.p(576.0, 612.0), m.p(624.0, 612.0)], Stroke::new(8.5 * k, Color32::from_rgb(214, 220, 230)));
    p.line_segment([m.p(578.0 - open, 612.0), m.p(600.0 - open, 612.0)], Stroke::new(4.5 * k, GLASS));
    p.line_segment([m.p(600.0 + open, 612.0), m.p(622.0 + open, 612.0)], Stroke::new(4.5 * k, GLASS));
    let led = if linked { GREEN } else { Color32::from_rgb(170, 166, 180) };
    p.circle_filled(m.p(632.0, 612.0), 2.2 * k, led);
    if linked {
        let label = format!("↔  {}", links.join(" · "));
        let f = semi((10.0 * k).max(8.0));
        let g = p.layout_no_wrap(label, f, Color32::WHITE);
        let r = Rect::from_center_size(m.p(600.0, 572.0), g.size() + vec2(16.0 * k, 7.0 * k));
        shadow(p, r, r.height() / 2.0, k, 0.8);
        p.rect_filled(r, CornerRadius::same((r.height() / 2.0) as u8), if active { GREEN } else { BRAND });
        p.galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    }
}

#[allow(clippy::too_many_arguments)]
fn pill(p: &Painter, c: Pos2, text: &str, font: FontId, fg: Color32, bg: Color32, dot: Option<Color32>, k: f32) -> Rect {
    let g = p.layout_no_wrap(text.to_string(), font, fg);
    let dot_w = if dot.is_some() { 12.0 * k } else { 0.0 };
    let size = g.size() + vec2(16.0 * k + dot_w, 7.0 * k);
    let r = Rect::from_center_size(c, size);
    let rad = CornerRadius::same((size.y / 2.0) as u8);
    p.rect_filled(r.translate(vec2(0.0, 1.5 * k)), rad, Color32::from_black_alpha(20));
    p.rect_filled(r, rad, bg);
    if let Some(d) = dot {
        p.circle_filled(pos2(r.left() + 10.0 * k, r.center().y), 3.5 * k, d);
    }
    p.galley(pos2(r.left() + 8.0 * k + dot_w, r.center().y - g.size().y / 2.0), g, fg);
    r
}

/// Room tags, pinned to the top-left corner inside each room.
fn labels(p: &Painter, m: &Map) {
    let k = m.k;
    let f = semi((10.5 * k).max(8.0));
    let bg = Color32::from_rgba_unmultiplied(255, 255, 255, 240);
    for (x, y, text, dot) in [
        (16.0, 16.0, "Work area", GOLD),
        (636.0, 16.0, "Meeting room", PRIMARY),
        (636.0, 258.0, "Recreation", TEAL),
        (636.0, 438.0, "Rest area", CORAL),
        (16.0, TOP + 16.0, "Server room", SERVER),
    ] {
        let g = p.layout_no_wrap(text.to_string(), f.clone(), INK);
        let size = g.size() + vec2(28.0 * k, 7.0 * k);
        let c = m.p(x, y) + size / 2.0;
        pill(p, c, text, f.clone(), INK, bg, Some(dot), k);
    }
}

// ---------------- furniture ----------------

fn plant(p: &Painter, m: &Map, x: f32, y: f32, r: f32) {
    let k = m.k;
    let c = m.p(x, y);
    p.circle_filled(c + vec2(2.5, 3.5) * k, r * 0.95 * k, Color32::from_black_alpha(28));
    p.circle_filled(c, r * 0.62 * k, dark(POT, 0.85));
    p.circle_filled(c, r * 0.55 * k, POT);
    p.circle_filled(c, r * 0.45 * k, Color32::from_rgb(92, 66, 48));
    let n = 9;
    for i in 0..n {
        let ang = i as f32 / n as f32 * std::f32::consts::TAU + hash((x * 7.0 + y) as u32) * 2.0;
        let col = if i % 2 == 0 { LEAF } else { LEAF2 };
        leaf(p, c, ang, r * (0.9 + 0.2 * hash(i + x as u32)) * k, r * 0.26 * k, col);
    }
    for i in 0..5 {
        let ang = i as f32 / 5.0 * std::f32::consts::TAU + 0.6;
        leaf(p, c, ang, r * 0.6 * k, r * 0.2 * k, Color32::from_rgb(136, 196, 120));
    }
}

fn mug(p: &Painter, m: &Map, x: f32, y: f32, col: Color32, steam: Option<f32>) {
    let k = m.k;
    let c = m.p(x, y);
    p.circle_filled(c + vec2(1.0, 1.5) * k, 5.5 * k, Color32::from_black_alpha(30));
    p.circle_filled(c, 5.5 * k, col);
    p.circle_filled(c, 4.0 * k, Color32::from_rgb(110, 72, 44));
    p.circle_filled(c + vec2(-1.2, -1.2) * k, 1.2 * k, a(Color32::WHITE, 0.4));
    p.rect_filled(Rect::from_center_size(c + vec2(6.5, 0.0) * k, vec2(3.0, 4.0) * k), CornerRadius::same((1.5 * k) as u8), col);
    if let Some(t) = steam {
        for i in 0..2 {
            let f = (t * 0.7 + i as f32 * 0.5) % 1.0;
            let base = c + vec2(i as f32 * 3.0 - 1.5, -6.0 - f * 10.0) * k;
            let pts: Vec<Pos2> = (0..5).map(|j| base + vec2(((j as f32 + t * 3.0).sin()) * 1.5, -(j as f32) * 2.0) * k).collect();
            p.add(Shape::line(pts, Stroke::new(1.0 * k, Color32::from_rgba_unmultiplied(255, 255, 255, (160.0 * (1.0 - f)) as u8))));
        }
    }
}

fn office_chair(p: &Painter, m: &Map, x: f32, y: f32, ang: f32, col: Color32) {
    // top-down: round seat with a backrest arc on the side facing `ang`
    let k = m.k;
    let c = m.p(x, y);
    p.circle_filled(c + vec2(1.5, 2.5) * k, 11.0 * k, Color32::from_black_alpha(28));
    p.circle_filled(c, 10.0 * k, col);
    p.circle_filled(c + vec2(-2.0, -2.0) * k, 5.0 * k, a(Color32::WHITE, 0.12));
    let d = vec2(ang.cos(), ang.sin());
    let n = vec2(-d.y, d.x);
    p.add(Shape::line(
        (0..=8).map(|i| {
            let f = i as f32 / 8.0 * 2.0 - 1.0;
            c + (d * (10.0 - f * f * 3.0) + n * f * 10.0) * k
        }).collect(),
        Stroke::new(4.0 * k, dark(col, 0.7)),
    ));
}

fn work_area(p: &Painter, m: &Map, office: &OfficeView) {
    let k = m.k;
    // office sign with the logo
    let g = p.layout_no_wrap(office.name.to_string(), bold((19.0 * k).max(11.0)), INK);
    let logo_w = if office.logo.is_some() { 30.0 * k } else { 0.0 };
    let c = m.p(290.0, 58.0);
    let r = Rect::from_center_size(c, g.size() + vec2(34.0 * k + logo_w, 16.0 * k));
    shadow(p, r, 8.0 * k, k, 1.0);
    p.rect_filled(r, cr(m, 8.0), Color32::WHITE);
    let rr = (8.0 * k) as u8;
    p.rect_filled(Rect::from_min_max(pos2(r.left(), r.bottom() - 4.0 * k), r.right_bottom()), CornerRadius { nw: 0, ne: 0, sw: rr, se: rr }, office.accent);
    if let Some(tex) = office.logo {
        let lr = Rect::from_center_size(pos2(r.left() + 12.0 * k + logo_w / 2.0 - 4.0 * k, c.y - 1.0 * k), vec2(24.0, 24.0) * k);
        p.image(tex, lr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    p.galley(pos2(r.left() + 17.0 * k + logo_w, c.y - g.size().y / 2.0 - 1.0 * k), g, INK);
    plant(p, m, 34.0, 66.0, 18.0);
    plant(p, m, 546.0, 34.0, 16.0);
    plant(p, m, 34.0, 588.0, 18.0);
    plant(p, m, 546.0, 588.0, 18.0);
    plant(p, m, 290.0, 335.0, 13.0);
    // water cooler with cups
    let wc = m.p(32.0, 335.0);
    p.circle_filled(wc + vec2(2.0, 3.0) * k, 15.0 * k, Color32::from_black_alpha(26));
    p.circle_filled(wc, 14.0 * k, Color32::from_rgb(236, 238, 242));
    p.circle_filled(wc, 10.5 * k, Color32::from_rgb(120, 186, 236));
    p.circle_filled(wc + vec2(-3.0, -3.0) * k, 4.0 * k, a(Color32::WHITE, 0.55));
    for i in 0..3 {
        p.circle_filled(m.p(26.0 + i as f32 * 6.0, 357.0), 2.6 * k, Color32::WHITE);
        p.circle_stroke(m.p(26.0 + i as f32 * 6.0, 357.0), 2.6 * k, Stroke::new(0.6 * k, STEEL));
    }
    // printer with paper tray
    let pr = m.r(436.0, 574.0, 500.0, 604.0);
    shadow(p, pr, 4.0 * k, k, 0.8);
    block(p, pr, 4.0 * k, Color32::from_rgb(238, 238, 242), k);
    p.rect_filled(m.r(446.0, 568.0, 490.0, 578.0), cr(m, 1.0), Color32::WHITE);
    p.rect_stroke(m.r(446.0, 568.0, 490.0, 578.0), cr(m, 1.0), Stroke::new(0.6 * k, STEEL), StrokeKind::Inside);
    p.rect_filled(m.r(444.0, 590.0, 478.0, 596.0), cr(m, 1.0), Color32::from_rgb(60, 62, 76));
    p.circle_filled(m.p(490.0, 590.0), 2.0 * k, GREEN);
    // bins between desks
    for (x, y) in [(149.0, 252.0), (431.0, 252.0), (290.0, 518.0)] {
        p.circle_filled(m.p(x, y), 6.0 * k, Color32::from_rgb(120, 124, 140));
        p.circle_filled(m.p(x, y), 4.6 * k, Color32::from_rgb(80, 82, 96));
    }
}

fn meeting_room(p: &Painter, m: &Map, t: f64, board_busy: bool, meeting: bool) {
    let k = m.k;
    let t = t as f32;
    // whiteboard on the wall
    let mw = m.shifted(0.0, 20.0);
    let b = mw.r(645.0, 16.0, 765.0, 92.0);
    shadow(p, b, 3.0 * k, k, 1.0);
    p.rect_filled(b, cr(&mw, 3.0), Color32::from_rgb(196, 200, 210));
    let inner = b.shrink(3.5 * k);
    vgrad(p, inner, Color32::WHITE, Color32::from_rgb(242, 244, 248));
    for (x, y, c) in [(652.0, 24.0, CORAL), (666.0, 24.0, GOLD), (652.0, 40.0, TEAL), (680.0, 24.0, PRIMARY), (666.0, 40.0, GOLD)] {
        let r = mw.r(x, y, x + 11.0, y + 11.0);
        p.rect_filled(r.translate(vec2(0.6, 0.8) * k), 0.0, Color32::from_black_alpha(20));
        p.rect_filled(r, 0.0, light(c, 0.45));
        p.line_segment([mw.p(x + 2.0, y + 4.0), mw.p(x + 9.0, y + 4.0)], Stroke::new(0.7 * k, a(dark(c, 0.6), 0.6)));
        p.line_segment([mw.p(x + 2.0, y + 7.0), mw.p(x + 7.0, y + 7.0)], Stroke::new(0.7 * k, a(dark(c, 0.6), 0.6)));
    }
    for (i, h) in [18.0, 30.0, 24.0, 38.0].iter().enumerate() {
        let x = 700.0 + i as f32 * 13.0;
        p.rect_filled(mw.r(x, 82.0 - h, x + 9.0, 82.0), 0.0, a([PRIMARY, TEAL, CORAL, GOLD][i], 0.75));
    }
    p.line_segment([mw.p(697.0, 82.5), mw.p(754.0, 82.5)], Stroke::new(0.8 * k, MUTED));
    let grow = if board_busy { (t * 0.4).fract() } else { 1.0 };
    let pts: Vec<Pos2> = (0..=20)
        .take((grow * 20.0) as usize + 1)
        .map(|i| {
            let f = i as f32 / 20.0;
            mw.p(650.0 + f * 40.0, 76.0 - (f * 6.0).sin() * 7.0 - f * 6.0)
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(1.5 * k, PRIMARY)));
    // marker tray
    p.rect_filled(mw.r(672.0, 92.0, 740.0, 97.0), cr(&mw, 1.0), Color32::from_rgb(170, 174, 186));
    for (i, c) in [RED, PRIMARY, Color32::from_rgb(40, 40, 50), GREEN].iter().enumerate() {
        let x = 680.0 + i as f32 * 13.0;
        p.rect_filled(mw.r(x, 92.5, x + 9.0, 95.5), cr(&mw, 1.0), *c);
    }
    // big screen
    let tv = m.r(800.0, 16.0, 900.0, 72.0);
    shadow(p, tv, 3.0 * k, k, 1.0);
    p.rect_filled(tv, cr(m, 3.0), Color32::from_rgb(30, 28, 42));
    let scr = tv.shrink(3.0 * k);
    if meeting {
        vgrad(p, scr, Color32::from_rgb(60, 36, 120), Color32::from_rgb(34, 20, 70));
        p.rect_filled(m.r(808.0, 24.0, 850.0, 28.0), 1.0, a(Color32::WHITE, 0.85));
        for i in 0..5 {
            let h = 8.0 + ((t * 1.5 + i as f32).sin() * 0.5 + 0.5) * 22.0;
            let x = 810.0 + i as f32 * 16.0;
            p.rect_filled(m.r(x, 64.0 - h, x + 10.0, 64.0), 0.0, [GOLD, CORAL, TEAL, light(PRIMARY, 0.4), GOLD][i]);
        }
    } else {
        vgrad(p, scr, Color32::from_rgb(44, 42, 60), Color32::from_rgb(24, 22, 34));
        p.add(Shape::convex_polygon(vec![m.p(806.0, 20.0), m.p(830.0, 20.0), m.p(812.0, 68.0), m.p(806.0, 68.0)], a(Color32::WHITE, 0.06), Stroke::NONE));
    }
    // chairs around the table
    for x in [728.0, 786.0, 844.0, 902.0] {
        office_chair(p, m, x, 136.0, -std::f32::consts::FRAC_PI_2, CHAIR);
        office_chair(p, m, x, 220.0, std::f32::consts::FRAC_PI_2, CHAIR);
    }
    office_chair(p, m, 688.0, 178.0, std::f32::consts::PI, CHAIR);
    // table
    let tb = m.r(700.0, 148.0, 930.0, 208.0);
    shadow(p, tb, 14.0 * k, k, 1.2);
    p.rect_filled(tb, cr(m, 14.0), WALNUT);
    for i in 0..5 {
        let y = 156.0 + i as f32 * 10.0;
        let pts: Vec<Pos2> = (0..=10).map(|j| m.p(708.0 + j as f32 * 21.4, y + ((j as f32 * 0.9 + i as f32) * 1.1).sin() * 1.5)).collect();
        p.add(Shape::line(pts, Stroke::new(0.8 * k, Color32::from_rgba_unmultiplied(90, 56, 30, 50))));
    }
    p.rect_stroke(tb, cr(m, 14.0), Stroke::new(1.5 * k, dark(WALNUT, 0.75)), StrokeKind::Inside);
    p.rect_filled(m.r(712.0, 151.0, 918.0, 154.0), cr(m, 1.0), a(Color32::WHITE, 0.18));
    // laptops, notepads, cups, the conference phone
    for (x, y, open) in [(730.0, 154.0, true), (888.0, 186.0, true), (790.0, 184.0, false)] {
        let base = m.r(x, y, x + 26.0, y + 16.0);
        p.rect_filled(base, cr(m, 2.0), STEEL);
        if open {
            p.rect_filled(m.r(x + 2.0, y + 2.0, x + 24.0, y + 9.0), cr(m, 1.0), Color32::from_rgb(90, 96, 112));
            p.rect_filled(m.r(x + 9.0, y + 11.0, x + 17.0, y + 14.0), cr(m, 1.0), Color32::from_rgb(170, 176, 190));
        }
    }
    for (x, y) in [(770.0, 156.0), (850.0, 186.0), (836.0, 156.0)] {
        p.rect_filled(m.r(x, y, x + 15.0, y + 18.0), cr(m, 1.0), Color32::WHITE);
        for j in 0..3 {
            p.line_segment([m.p(x + 3.0, y + 5.0 + j as f32 * 4.0), m.p(x + 12.0, y + 5.0 + j as f32 * 4.0)], Stroke::new(0.6 * k, a(MUTED, 0.6)));
        }
    }
    mug(p, m, 762.0, 192.0, Color32::WHITE, None);
    mug(p, m, 870.0, 162.0, light(PRIMARY, 0.6), None);
    let ph = m.p(815.0, 172.0);
    p.add(Shape::convex_polygon(vec![ph + vec2(0.0, -7.0) * k, ph + vec2(7.0, 5.0) * k, ph + vec2(-7.0, 5.0) * k], Color32::from_rgb(50, 50, 62), Stroke::NONE));
    p.circle_filled(ph + vec2(0.0, 1.0) * k, 1.8 * k, if meeting { GREEN } else { Color32::from_rgb(90, 90, 100) });
    // credenza with a plant
    let cz = m.r(940.0, 30.0, 986.0, 110.0);
    shadow(p, cz, 3.0 * k, k, 0.8);
    block(p, cz, 3.0 * k, OAK, k);
    plant(p, m, 963.0, 52.0, 13.0);
    for y in [80.0, 96.0] {
        p.rect_filled(m.r(950.0, y, 976.0, y + 10.0), cr(m, 1.0), [CORAL, TEAL][(y as i32 / 16) as usize % 2]);
    }
}

fn rec_room(p: &Painter, m: &Map, t: f64, ping: bool, arcade: bool, coffee: bool) {
    let k = m.k;
    let t = t as f32;
    // arcade cabinet
    let ma = m.shifted(0.0, 22.0);
    let ab = ma.r(648.0, 256.0, 702.0, 312.0);
    shadow(p, ab, 5.0 * k, k, 1.0);
    p.rect_filled(ab, cr(&ma, 5.0), BRAND);
    for (i, c) in [GOLD, CORAL, TEAL].iter().enumerate() {
        let y = 300.0 + i as f32 * 3.0;
        p.line_segment([ma.p(650.0, y), ma.p(700.0, y)], Stroke::new(1.5 * k, a(*c, 0.8)));
    }
    p.rect_filled(ma.r(652.0, 258.0, 698.0, 263.0), cr(&ma, 2.0), GOLD);
    let scr = ma.r(656.0, 265.0, 694.0, 289.0);
    p.rect_filled(scr, cr(&ma, 2.0), Color32::from_rgb(10, 14, 30));
    let glowk = if arcade { 1.0 } else { 0.45 };
    for row in 0..2 {
        for col in 0..4 {
            let x = 661.0 + col as f32 * 8.0 + if arcade { (t * 2.0).sin() * 3.0 } else { 0.0 };
            let y = 269.0 + row as f32 * 6.0;
            p.rect_filled(ma.r(x, y, x + 5.0, y + 3.0), 0.0, a([Color32::from_rgb(120, 240, 200), Color32::from_rgb(250, 120, 200)][row], glowk));
        }
    }
    if arcade {
        let bx = 662.0 + ((t * 1.7).sin() * 0.5 + 0.5) * 26.0;
        p.rect_filled(ma.r(bx, 284.0, bx + 6.0, 287.0), 0.0, Color32::WHITE);
        glow(p, scr.center(), 30.0 * k, Color32::from_rgb(120, 240, 200), 1.0);
    }
    p.circle_filled(ma.p(664.0, 296.0), 3.5 * k, Color32::from_rgb(30, 30, 40));
    p.circle_filled(ma.p(664.0, 294.5), 2.2 * k, RED);
    p.circle_filled(ma.p(680.0, 296.0), 2.6 * k, CORAL);
    p.circle_filled(ma.p(688.0, 296.0), 2.6 * k, GOLD);
    // ping pong table
    let tb = m.r(740.0, 306.0, 860.0, 370.0);
    shadow(p, tb, 3.0 * k, k, 1.2);
    p.rect_filled(tb, cr(m, 3.0), Color32::from_rgb(34, 104, 146));
    p.rect_filled(m.r(742.0, 308.0, 858.0, 322.0), 0.0, a(Color32::WHITE, 0.06));
    p.rect_stroke(tb, cr(m, 3.0), Stroke::new(2.0 * k, Color32::WHITE), StrokeKind::Inside);
    p.line_segment([m.p(742.0, 338.0), m.p(858.0, 338.0)], Stroke::new(1.0 * k, a(Color32::WHITE, 0.8)));
    p.line_segment([m.p(801.0, 302.0), m.p(801.0, 374.0)], Stroke::new(3.0 * k, Color32::from_black_alpha(40)));
    p.line_segment([m.p(800.0, 302.0), m.p(800.0, 374.0)], Stroke::new(2.5 * k, Color32::from_rgb(236, 236, 242)));
    for y in [302.0, 374.0] {
        p.circle_filled(m.p(800.0, y), 2.5 * k, Color32::from_rgb(60, 62, 74));
    }
    if !ping {
        for (x, y, ang) in [(760.0_f32, 352.0_f32, 0.4_f32), (842.0, 322.0, -0.6)] {
            let c = m.p(x, y);
            p.circle_filled(c, 6.5 * k, RED);
            p.line_segment([c, c + vec2(ang.cos(), ang.sin()) * 10.0 * k], Stroke::new(2.5 * k, Color32::from_rgb(150, 100, 60)));
        }
    }
    let (bx, by, h) = if ping {
        let s = (t * 2.2).sin();
        (800.0 + s * 48.0, 338.0, (t * 4.4).sin().abs() * 14.0)
    } else {
        (826.0, 350.0, 0.0)
    };
    p.circle_filled(m.p(bx + 2.0, by + 2.0), 2.6 * k, Color32::from_black_alpha(50));
    p.circle_filled(m.p(bx, by - h), 3.0 * k, Color32::from_rgb(255, 242, 210));
    // coffee bar with pendant lights
    for y in [296.0, 360.0] {
        glow(p, m.p(966.0, y), 34.0 * k, Color32::from_rgb(255, 220, 150), 1.0);
    }
    let cb = m.r(944.0, 258.0, 988.0, 424.0);
    shadow(p, cb, 4.0 * k, k, 1.0);
    p.rect_filled(cb, cr(m, 4.0), OAK);
    for i in 0..4 {
        let x = 950.0 + i as f32 * 10.0;
        p.line_segment([m.p(x, 260.0), m.p(x + 1.0, 422.0)], Stroke::new(0.7 * k, Color32::from_rgba_unmultiplied(120, 80, 40, 40)));
    }
    p.rect_stroke(cb, cr(m, 4.0), Stroke::new(1.2 * k, DESK_EDGE), StrokeKind::Inside);
    // espresso machine
    let em = m.r(949.0, 266.0, 984.0, 304.0);
    vgrad(p, em, Color32::from_rgb(214, 218, 228), Color32::from_rgb(140, 146, 160));
    p.rect_stroke(em, cr(m, 3.0), Stroke::new(1.0 * k, Color32::from_rgb(110, 114, 128)), StrokeKind::Inside);
    p.rect_filled(m.r(952.0, 268.0, 981.0, 276.0), cr(m, 1.0), Color32::from_rgb(40, 40, 52));
    p.circle_filled(m.p(977.0, 272.0), 1.6 * k, if coffee { GREEN } else { RED });
    for x in [958.0, 974.0] {
        p.rect_filled(m.r(x - 3.0, 282.0, x + 3.0, 292.0), cr(m, 1.0), Color32::from_rgb(60, 62, 74));
    }
    mug(p, m, 958.0, 298.0, Color32::WHITE, if coffee { Some(t) } else { None });
    for y in [320.0, 334.0, 348.0] {
        mug(p, m, 962.0, y, [Color32::WHITE, light(CORAL, 0.4), light(TEAL, 0.4)][((y - 320.0) / 14.0) as usize], None);
    }
    p.circle_filled(m.p(966.0, 380.0), 10.0 * k, Color32::from_rgb(236, 236, 240));
    for (dx, dy, c) in [(-3.0, -2.0, CORAL), (3.0, 0.0, GOLD), (0.0, 4.0, GREEN), (-4.0, 3.0, Color32::from_rgb(170, 60, 90))] {
        p.circle_filled(m.p(966.0 + dx, 380.0 + dy), 3.5 * k, c);
    }
    // mini fridge
    let fr = m.r(950.0, 398.0, 982.0, 420.0);
    block(p, fr, 2.0 * k, Color32::from_rgb(244, 244, 248), k);
    p.line_segment([m.p(954.0, 402.0), m.p(954.0, 416.0)], Stroke::new(1.5 * k, STEEL));
    // bistro table with stools
    let bt = m.p(690.0, 396.0);
    p.circle_filled(bt + vec2(2.0, 3.0) * k, 16.0 * k, Color32::from_black_alpha(26));
    p.circle_filled(bt, 15.0 * k, Color32::WHITE);
    p.circle_stroke(bt, 15.0 * k, Stroke::new(1.0 * k, STEEL));
    mug(p, m, 686.0, 393.0, light(GOLD, 0.4), None);
    for dx in [-25.0, 25.0] {
        let c = m.p(690.0 + dx, 396.0);
        p.circle_filled(c + vec2(1.0, 2.0) * k, 8.0 * k, Color32::from_black_alpha(26));
        p.circle_filled(c, 7.5 * k, CHAIR);
        p.circle_filled(c, 5.0 * k, light(CHAIR, 0.15));
    }
}

/// Server racks, a console and the second brain, above the work area. Racks blink while
/// connected, and data streams to the console while an agent searches.
fn server_room(p: &Painter, m: &Map, t: f64, office: &OfficeView, busy: bool) {
    let k = m.k;
    let t = t as f32;
    let on = office.brain.is_some();
    let (y0, y1) = (TOP + 8.0, 8.0);
    // raised floor: grey tiles, some perforated for cooling
    p.rect_filled(m.r(8.0, y0, 572.0, y1), 0.0, Color32::from_rgb(208, 212, 222));
    let mut i = 0u32;
    let mut ty = y0;
    while ty < y1 {
        let mut tx = 8.0;
        while tx < 572.0 {
            let r = m.r(tx, ty, (tx + 30.0_f32).min(572.0), (ty + 30.0_f32).min(y1));
            p.rect_filled(r, 0.0, vary(Color32::from_rgb(210, 214, 224), hash(i + 900), 0.03));
            p.rect_stroke(r, 0.0, Stroke::new(0.8 * k, Color32::from_rgba_unmultiplied(120, 126, 146, 50)), StrokeKind::Inside);
            if i % 4 == 1 && ty + 30.0 <= y1 && tx + 30.0 <= 572.0 {
                for dy in 0..4 {
                    for dx in 0..4 {
                        p.circle_filled(m.p(tx + 7.0 + dx as f32 * 5.5, ty + 7.0 + dy as f32 * 5.5), 0.9 * k, Color32::from_rgba_unmultiplied(90, 96, 116, 90));
                    }
                }
            }
            tx += 30.0;
            i += 1;
        }
        ty += 30.0;
    }
    vgrad(p, m.r(8.0, y0, 572.0, y0 + 10.0), Color32::from_black_alpha(30), Color32::TRANSPARENT);
    hgrad(p, m.r(8.0, y0, 18.0, y1), Color32::from_black_alpha(24), Color32::TRANSPARENT);
    if on {
        glow(p, m.p(480.0, -70.0), 80.0 * k, Color32::from_rgb(150, 120, 255), 0.8 + 0.2 * (t * 1.3).sin());
    }
    // a rack seen from above, with status lights along the side facing the room
    let rack = |x0: f32, ry0: f32, x1: f32, ry1: f32, seed: u32, lights_below: bool| {
        let r = m.r(x0, ry0, x1, ry1);
        shadow(p, r, 3.0 * k, k, 1.0);
        p.rect_filled(r, cr(m, 3.0), Color32::from_rgb(38, 40, 54));
        p.rect_stroke(r, cr(m, 3.0), Stroke::new(1.0 * k, Color32::from_rgb(70, 74, 96)), StrokeKind::Inside);
        let fy = if lights_below { ry1 - 6.0 } else { ry0 + 6.0 };
        let mut x = x0 + 5.0;
        let mut u = 0u32;
        while x < x1 - 5.0 {
            p.line_segment([m.p(x + 5.0, ry0 + 3.0), m.p(x + 5.0, ry1 - 3.0)], Stroke::new(0.7 * k, Color32::from_rgb(58, 62, 80)));
            let h = hash(seed * 31 + u);
            let blink = ((t * (1.5 + h * 3.0) + h * 10.0).sin() > 0.1) as u8 as f32;
            let col = if !on {
                a(AMBER, 0.45)
            } else if busy && h > 0.5 {
                a(Color32::from_rgb(170, 140, 255), 0.4 + 0.6 * blink)
            } else {
                a(Color32::from_rgb(90, 230, 150), 0.35 + 0.65 * blink)
            };
            p.circle_filled(m.p(x + 2.5, fy), 1.4 * k, col);
            p.circle_filled(m.p(x + 2.5, fy + if lights_below { -4.0 } else { 4.0 }), 1.1 * k, a(Color32::from_rgb(90, 170, 255), if on { 0.3 + 0.5 * h } else { 0.15 }));
            x += 7.0;
            u += 1;
        }
    };
    // a row along the back wall and a shorter row in front, leaving the door path clear
    for j in 0..8 {
        let x = 150.0 + j as f32 * 51.0;
        rack(x, y0 + 6.0, x + 46.0, y0 + 46.0, j, true);
    }
    for j in 0..5 {
        let x = 26.0 + j as f32 * 50.0;
        rack(x, -76.0, x + 45.0, -38.0, 20 + j, false);
    }
    // cable tray from the racks to the console, with data flowing while someone searches
    p.line_segment([m.p(40.0, -94.0), m.p(430.0, -94.0)], Stroke::new(4.0 * k, Color32::from_rgba_unmultiplied(70, 74, 96, 70)));
    if busy && on {
        for n in 0..7 {
            let f = ((t * 0.7 + n as f32 / 7.0) % 1.0).abs();
            p.circle_filled(m.p(40.0 + f * 390.0, -94.0), 2.2 * k, a(Color32::from_rgb(190, 160, 255), 0.4 + f * 0.6));
        }
    }
    // console desk with a monitor and the brain
    let desk = m.r(424.0, -88.0, 552.0, -48.0);
    shadow(p, desk, 4.0 * k, k, 1.0);
    p.rect_filled(desk, cr(m, 4.0), Color32::from_rgb(70, 74, 96));
    p.rect_stroke(desk, cr(m, 4.0), Stroke::new(1.2 * k, Color32::from_rgb(110, 116, 140)), StrokeKind::Inside);
    let mon = m.r(432.0, -83.0, 468.0, -61.0);
    p.rect_filled(mon, cr(m, 2.0), Color32::from_rgb(14, 18, 34));
    if on {
        for l in 0..4 {
            let w = 8.0 + hash(l + (t * if busy { 4.0 } else { 0.5 }) as u32) * 20.0;
            p.line_segment([m.p(435.0, -79.0 + l as f32 * 4.5), m.p(435.0 + w, -79.0 + l as f32 * 4.5)], Stroke::new(1.2 * k, a(Color32::from_rgb(150, 230, 200), 0.8)));
        }
    }
    p.rect_filled(m.r(436.0, -57.0, 464.0, -51.0), cr(m, 1.5), Color32::from_rgb(52, 56, 74));
    let c = m.p(510.0, -70.0);
    let pulse = if busy { 1.0 + 0.06 * (t * 6.0).sin() } else { 1.0 + 0.03 * (t * 1.6).sin() };
    let (lobe, fold) = if on { (Color32::from_rgb(206, 170, 255), Color32::from_rgb(140, 96, 220)) } else { (Color32::from_rgb(150, 150, 166), Color32::from_rgb(110, 110, 126)) };
    if on {
        glow(p, c, 34.0 * k * pulse, Color32::from_rgb(170, 130, 255), if busy { 1.6 } else { 1.0 });
    }
    p.add(Shape::convex_polygon(ellipse(c + vec2(0.0, 13.0) * k, 16.0 * k, 4.0 * k), Color32::from_rgb(40, 44, 62), Stroke::NONE));
    for dx in [-6.5, 6.5] {
        p.add(Shape::convex_polygon(ellipse(c + vec2(dx, 0.0) * k * pulse, 8.5 * k * pulse, 11.0 * k * pulse), lobe, Stroke::new(1.0 * k, fold)));
    }
    for (x0, yy0, x1, yy1) in [(-11.0, -4.0, -4.0, -6.0), (-12.0, 3.0, -3.0, 1.0), (4.0, -6.0, 11.0, -3.0), (3.0, 2.0, 12.0, 4.0), (-8.0, 8.0, -2.0, 6.0), (2.0, 6.0, 8.0, 9.0)] {
        p.line_segment([c + vec2(x0, yy0) * k * pulse, c + vec2(x1, yy1) * k * pulse], Stroke::new(1.0 * k, fold));
    }
    p.line_segment([c + vec2(0.0, -10.0) * k * pulse, c + vec2(0.0, 10.0) * k * pulse], Stroke::new(1.2 * k, fold));
    // status of the connection, on the open floor in front of the racks
    let f = semi((9.5 * k).max(7.5));
    let (text, dot) = match office.brain {
        Some((name, n)) => (format!("{name} · {n} notes"), GREEN),
        None if office.brain_loading => ("Reading notes...".to_string(), AMBER),
        None => ("Click to connect a second brain".to_string(), AMBER),
    };
    let g = p.layout_no_wrap(text.clone(), f.clone(), INK);
    let size = g.size() + vec2(28.0 * k, 7.0 * k);
    let cx = m.p(330.0, 0.0).x.min(m.p(416.0, 0.0).x - size.x / 2.0);
    pill(p, pos2(cx, m.p(0.0, -54.0).y), &text, f, INK, Color32::from_rgba_unmultiplied(255, 255, 255, 240), Some(dot), k);
}

fn rest_area(p: &Painter, m: &Map, accent: Color32, t: f64) {
    let k = m.k;
    let t = t as f32;
    let sofa = dark(accent, 0.85);
    // floor lamp glow
    glow(p, m.p(830.0, 452.0), 60.0 * k, Color32::from_rgb(255, 214, 140), 1.4 + 0.1 * (t * 0.5).sin());
    // sofa against the top wall
    let msf = m.shifted(0.0, 20.0);
    let body = msf.r(650.0, 436.0, 810.0, 490.0);
    shadow(p, body, 8.0 * k, k, 1.2);
    p.rect_filled(msf.r(656.0, 436.0, 804.0, 458.0), cr(&msf, 7.0), dark(accent, 0.62));
    for i in 0..6 {
        p.circle_filled(msf.p(672.0 + i as f32 * 24.0, 446.0), 1.3 * k, dark(accent, 0.45));
    }
    for (x0, x1) in [(664.0, 730.0), (730.0, 796.0)] {
        let c = msf.r(x0, 452.0, x1, 486.0);
        block(p, c, 6.0 * k, sofa, k);
        p.line_segment([msf.p(x0 + 6.0, 470.0), msf.p(x1 - 6.0, 470.0)], Stroke::new(0.8 * k, a(dark(accent, 0.6), 0.5)));
    }
    for x in [650.0, 792.0] {
        block(p, msf.r(x, 440.0, x + 18.0, 490.0), 7.0 * k, dark(accent, 0.72), k);
    }
    // throw pillows
    for (x, c, rot) in [(676.0, GOLD, 0.25_f32), (780.0, light(CORAL, 0.2), -0.3)] {
        let ctr = msf.p(x, 458.0);
        let pts: Vec<Pos2> = [(-8.0, -7.0), (8.0, -7.0), (8.0, 7.0), (-8.0, 7.0)]
            .iter()
            .map(|(px, py): &(f32, f32)| ctr + vec2(px * rot.cos() - py * rot.sin(), px * rot.sin() + py * rot.cos()) * k)
            .collect();
        p.add(Shape::convex_polygon(pts, c, Stroke::new(1.0 * k, dark(c, 0.8))));
    }
    // coffee table with books, a mug and a succulent
    let ct = msf.r(700.0, 506.0, 770.0, 532.0);
    shadow(p, ct, 8.0 * k, k, 1.0);
    p.rect_filled(ct, cr(&msf, 8.0), OAK);
    p.rect_stroke(ct, cr(&msf, 8.0), Stroke::new(1.0 * k, DESK_EDGE), StrokeKind::Inside);
    p.rect_filled(msf.r(708.0, 510.0, 728.0, 524.0), cr(&msf, 1.0), light(CORAL, 0.25));
    p.rect_filled(msf.r(710.0, 512.0, 730.0, 526.0), cr(&msf, 1.0), light(TEAL, 0.25));
    mug(p, &msf, 744.0, 519.0, Color32::WHITE, None);
    p.circle_filled(msf.p(760.0, 516.0), 4.0 * k, POT);
    for i in 0..5 {
        leaf(p, msf.p(760.0, 516.0), i as f32 * 1.26, 6.0 * k, 2.0 * k, LEAF2);
    }
    // floor lamp
    let lc = m.p(830.0, 448.0);
    p.circle_filled(lc + vec2(1.5, 2.0) * k, 11.0 * k, Color32::from_black_alpha(24));
    p.circle_filled(lc, 11.0 * k, Color32::from_rgb(252, 240, 204));
    p.circle_stroke(lc, 11.0 * k, Stroke::new(1.2 * k, Color32::from_rgb(220, 196, 130)));
    p.circle_filled(lc, 3.0 * k, Color32::from_rgb(255, 250, 230));
    // bookshelf
    let bs = m.r(850.0, 436.0, 976.0, 502.0);
    shadow(p, bs, 3.0 * k, k, 1.0);
    p.rect_filled(bs, cr(m, 3.0), WALNUT);
    p.rect_filled(bs.shrink(3.0 * k), cr(m, 2.0), dark(WALNUT, 0.55));
    let book_cols = [CORAL, PRIMARY, TEAL, GOLD, GREEN, Color32::from_rgb(176, 132, 220), Color32::from_rgb(90, 96, 112), Color32::from_rgb(230, 226, 214)];
    for (row, y) in [442.0, 462.0, 482.0].iter().enumerate() {
        let mut x = 855.0;
        let mut i = row * 3;
        while x < 966.0 {
            if row == 1 && (906.0..922.0).contains(&x) {
                // a small plant on the middle shelf
                p.circle_filled(m.p(914.0, y + 11.0), 4.0 * k, POT);
                for j in 0..5 {
                    leaf(p, m.p(914.0, y + 9.0), -std::f32::consts::FRAC_PI_2 + (j as f32 - 2.0) * 0.5, 9.0 * k, 2.2 * k, LEAF2);
                }
                x = 922.0;
                continue;
            }
            let w = 5.0 + ((i * 7) % 4) as f32;
            let h = 14.0 - ((i * 5) % 4) as f32;
            let c = book_cols[i % book_cols.len()];
            p.rect_filled(m.r(x, y + 16.0 - h, x + w, y + 16.0), 0.0, c);
            p.line_segment([m.p(x + 0.8, y + 16.0 - h), m.p(x + 0.8, y + 16.0)], Stroke::new(0.8 * k, a(Color32::WHITE, 0.3)));
            p.line_segment([m.p(x, y + 19.0 - h), m.p(x + w, y + 19.0 - h)], Stroke::new(0.6 * k, a(dark(c, 0.6), 0.8)));
            x += w + 1.2;
            i += 1;
        }
        p.line_segment([m.p(852.0, y + 16.5), m.p(974.0, y + 16.5)], Stroke::new(2.2 * k, dark(WALNUT, 0.85)));
    }
    // beanbags
    for (x, y, c) in [(955.0, 590.0, CORAL), (880.0, 594.0, light(TEAL, 0.1))] {
        let ctr = m.p(x, y);
        p.add(Shape::convex_polygon(ellipse(ctr + vec2(2.0, 3.0) * k, 25.0 * k, 17.0 * k), Color32::from_black_alpha(26), Stroke::NONE));
        p.add(Shape::convex_polygon(ellipse(ctr, 24.0 * k, 16.0 * k), c, Stroke::new(1.0 * k, dark(c, 0.8))));
        p.add(Shape::convex_polygon(ellipse(ctr + vec2(-6.0, -5.0) * k, 9.0 * k, 5.0 * k), a(Color32::WHITE, 0.22), Stroke::NONE));
        p.add(Shape::line(vec![ctr + vec2(-10.0, 4.0) * k, ctr + vec2(0.0, 7.0) * k, ctr + vec2(12.0, 3.0) * k], Stroke::new(0.8 * k, a(dark(c, 0.6), 0.6))));
    }
    plant(p, m, 650.0, 548.0, 15.0);
    plant(p, m, 976.0, 532.0, 12.0);
}

fn chair(p: &Painter, m: &Map, x: f32, y: f32, occupied: bool, col: Option<Color32>) {
    let k = m.k;
    let base = if occupied { CHAIR } else { light(CHAIR, 0.3) };
    // armrests
    for dx in [-25.0, 21.0] {
        let r = m.r(x + dx, y - 22.0, x + dx + 4.0, y - 4.0);
        p.rect_filled(r, cr(m, 2.0), dark(base, 0.85));
    }
    let r = m.r(x - 21.0, y - 46.0, x + 21.0, y - 6.0);
    shadow(p, r, 11.0 * k, k, 0.6);
    p.rect_filled(r, cr(m, 11.0), base);
    p.rect_filled(m.r(x - 15.0, y - 43.0, x + 15.0, y - 39.0), cr(m, 2.0), a(Color32::WHITE, 0.14));
    if let Some(c) = col.filter(|_| occupied) {
        p.rect_filled(m.r(x - 4.0, y - 45.0, x + 4.0, y - 43.0), cr(m, 1.0), a(c, 0.9));
    }
}

fn desk(p: &Painter, m: &Map, slot: usize, ac: Option<&Actor>, t: f64) {
    let (x, y) = seat(slot);
    desk_at(p, m, x, y, slot, ac, t);
}

fn desk_at(p: &Painter, m: &Map, x: f32, y: f32, slot: usize, ac: Option<&Actor>, t: f64) {
    let k = m.k;
    let ghost = ac.is_none();
    let al = if ghost { 0.6 } else { 1.0 };
    // top with a visible front edge
    let top = m.r(x - 58.0, y - 2.0, x + 58.0, y + 36.0);
    let front = m.r(x - 58.0, y + 30.0, x + 58.0, y + 42.0);
    shadow(p, top.union(front), 6.0 * k, k, al);
    p.rect_filled(front, cr(m, 6.0), a(dark(OAK, 0.72), al));
    p.rect_filled(top, cr(m, 6.0), a(OAK, al));
    for i in 0..3 {
        let gy = y + 6.0 + i as f32 * 10.0;
        let pts: Vec<Pos2> = (0..=8).map(|j| m.p(x - 54.0 + j as f32 * 13.5, gy + ((j as f32 + slot as f32 + i as f32) * 1.2).sin() * 1.2)).collect();
        p.add(Shape::line(pts, Stroke::new(0.7 * k, Color32::from_rgba_unmultiplied(150, 105, 60, (40.0 * al) as u8))));
    }
    p.rect_filled(m.r(x - 54.0, y, x + 54.0, y + 2.0), cr(m, 1.0), a(Color32::WHITE, 0.3 * al));
    let Some(ac) = ac else {
        pill(p, m.p(x, y + 17.0), "+  Hire", semi((11.0 * k).max(8.5)), PRIMARY, light(PRIMARY, 0.88), None, k);
        return;
    };
    let col = ac.look.shirt;
    let busy = matches!(ac.act, Act::Type | Act::Think | Act::Read) && ac.away.is_none();
    // laptop lid, seen from behind, with the screen's glow spilling over the top
    let lid = m.r(x - 19.0, y + 1.0, x + 19.0, y + 23.0);
    if busy {
        let pulse = 0.5 + 0.5 * ((t * 3.0) as f32).sin();
        glow(p, m.p(x, y), 22.0 * k, Color32::from_rgb(140, 200, 255), 1.0 + pulse);
    }
    vgrad(p, lid, Color32::from_rgb(222, 226, 234), Color32::from_rgb(186, 190, 202));
    p.rect_stroke(lid, cr(m, 3.0), Stroke::new(1.0 * k, Color32::from_rgb(150, 155, 170)), StrokeKind::Inside);
    p.circle_filled(lid.center(), 3.2 * k, col);
    p.circle_filled(lid.center() + vec2(-0.8, -0.8) * k, 1.0 * k, a(Color32::WHITE, 0.6));
    // mouse
    let mc = m.p(x + 26.0, y + 22.0);
    p.rect_filled(Rect::from_center_size(mc, vec2(12.0, 10.0) * k), cr(m, 2.0), a(dark(col, 0.5), 0.35));
    p.add(Shape::convex_polygon(ellipse(mc, 2.6 * k, 3.6 * k), Color32::from_rgb(240, 240, 244), Stroke::new(0.6 * k, STEEL)));
    // mug, steaming while they work
    mug(p, m, x + 42.0, y + 10.0, Color32::WHITE, if busy { Some(t as f32 + slot as f32) } else { None });
    // notebook and pen
    p.rect_filled(m.r(x - 49.0, y + 5.0, x - 29.0, y + 30.0), cr(m, 2.0), light(col, 0.55));
    p.rect_filled(m.r(x - 49.0, y + 5.0, x - 46.0, y + 30.0), 0.0, dark(col, 0.85));
    for i in 0..4 {
        let yy = y + 11.0 + i as f32 * 4.5;
        p.line_segment([m.p(x - 43.0, yy), m.p(x - 32.0, yy)], Stroke::new(0.8 * k, a(dark(col, 0.6), 0.5)));
    }
    p.line_segment([m.p(x - 27.0, y + 8.0), m.p(x - 23.0, y + 26.0)], Stroke::new(1.5 * k, Color32::from_rgb(40, 40, 52)));
    // a personal touch, different per desk
    match slot % 4 {
        0 => {
            // succulent
            p.circle_filled(m.p(x + 46.0, y + 28.0), 5.0 * k, POT);
            for j in 0..6 {
                leaf(p, m.p(x + 46.0, y + 28.0), j as f32 * 1.05, 6.5 * k, 2.2 * k, LEAF2);
            }
        }
        1 => {
            // headphones
            let c = m.p(x + 44.0, y + 28.0);
            p.add(Shape::line((0..=10).map(|i| c + vec2((i as f32 / 10.0 * std::f32::consts::PI).cos() * 7.0, -(i as f32 / 10.0 * std::f32::consts::PI).sin() * 5.0) * k).collect(), Stroke::new(1.8 * k, Color32::from_rgb(50, 50, 62))));
            for dx in [-7.0, 7.0] {
                p.circle_filled(c + vec2(dx, 1.0) * k, 3.2 * k, Color32::from_rgb(50, 50, 62));
            }
        }
        2 => {
            // photo frame
            let r = m.r(x + 39.0, y + 22.0, x + 53.0, y + 33.0);
            p.rect_filled(r, cr(m, 1.0), WALNUT);
            p.rect_filled(r.shrink(1.5 * k), 0.0, Color32::from_rgb(160, 200, 230));
            p.add(Shape::convex_polygon(vec![m.p(x + 41.0, y + 31.0), m.p(x + 46.0, y + 26.0), m.p(x + 51.0, y + 31.0)], Color32::from_rgb(90, 150, 100), Stroke::NONE));
        }
        _ => {
            // sticky notes
            for (j, c) in [GOLD, CORAL].iter().enumerate() {
                let r = m.r(x + 38.0 + j as f32 * 6.0, y + 22.0 + j as f32 * 3.0, x + 47.0 + j as f32 * 6.0, y + 31.0 + j as f32 * 3.0);
                p.rect_filled(r, 0.0, light(*c, 0.4));
            }
        }
    }
    // name plate and skill dots
    let name: String = if ac.name.chars().count() > 14 { ac.name.chars().take(13).collect::<String>() + "…" } else { ac.name.clone() };
    let bg = if ac.manager { light(GOLD, 0.72) } else { Color32::WHITE };
    let label = if ac.manager { format!("{name} · Manager") } else { name };
    pill(p, m.p(x, y + 54.0), &label, semi((11.0 * k).max(8.5)), INK, bg, Some(col), k);
    let n = ac.skill_cols.len().min(8) as f32;
    for (i, c) in ac.skill_cols.iter().take(8).enumerate() {
        let sx = x - (n - 1.0) * 5.5 + i as f32 * 11.0;
        p.circle_filled(m.p(sx, y + 70.0), 3.4 * k, Color32::WHITE);
        p.circle_filled(m.p(sx, y + 70.0), 2.6 * k, *c);
    }
}

// ---------------- people ----------------

#[derive(PartialEq)]
enum Item {
    None,
    Paper,
    Book,
    Mug,
    Paddle,
    Marker,
}

struct Pose {
    hl: Vec2,
    hr: Vec2,
    dy: f32,
    head_dx: f32,
    swing: f32,
    item: Item,
    sit: bool,
    eyes_closed: bool,
}

fn pose(ac: &Actor, t: f32) -> Pose {
    let mut ps = Pose { hl: vec2(-22.0, -8.0), hr: vec2(22.0, -8.0), dy: 0.0, head_dx: 0.0, swing: 0.0, item: Item::None, sit: false, eyes_closed: false };
    let tt = ac.tt;
    let away = ac.away.is_some();
    match ac.act {
        Act::Idle => {
            ps.dy = (t * 1.7 + ac.slot as f32).sin() * 0.8;
            if away {
                ps.hl = vec2(-24.0, -12.0);
                ps.hr = vec2(24.0, -12.0);
            }
        }
        Act::Type => {
            ps.hl.y -= 3.5 * (t * 26.0).sin().abs();
            ps.hr.y -= 3.5 * (t * 26.0 + 1.5).sin().abs();
            ps.head_dx = (t * 0.8).sin() * 0.8;
        }
        Act::Read => {
            ps.hl = vec2(-13.0, -26.0);
            ps.hr = vec2(13.0, -26.0);
            ps.item = Item::Paper;
            ps.head_dx = (t * 1.4).sin() * 1.2;
        }
        Act::Research => {
            ps.hl = vec2(-13.0, -26.0);
            ps.hr = vec2(13.0, -26.0);
            ps.item = Item::Book;
            ps.head_dx = (t * 1.4).sin() * 1.5;
        }
        Act::Present => {
            ps.hl = vec2(-24.0, -12.0);
            let wave = (t * 2.5).sin();
            ps.hr = vec2(30.0 + wave * 4.0, -70.0 + wave * 6.0);
            ps.item = Item::Marker;
            ps.head_dx = wave * 1.5;
        }
        Act::Think => {
            ps.hr = vec2(9.0, -52.0);
            ps.head_dx = (t * 2.4).sin() * 2.5;
        }
        Act::Walk => {
            ps.swing = (t * 13.0).sin() * 0.45;
            ps.dy = -(t * 13.0).sin().abs() * 2.5;
            ps.hl = vec2(-24.0 - ps.swing * 8.0, -12.0);
            ps.hr = vec2(24.0 + ps.swing * 8.0, -12.0);
        }
        Act::Done | Act::Stretch => {
            if tt < 2.4 {
                let up = (tt * 5.0).sin() * 4.0;
                ps.hl = vec2(-28.0, -94.0 + up);
                ps.hr = vec2(28.0, -94.0 - up);
            }
        }
        Act::Look => ps.head_dx = (tt * 2.8).sin() * 4.0,
        Act::Error => ps.head_dx = (tt * 10.0).sin() * (2.0 - tt).max(0.0),
        Act::Rest => {
            ps.sit = true;
            ps.eyes_closed = true;
            ps.dy = (t * 1.2).sin() * 1.0;
            ps.hl = vec2(-20.0, -6.0);
            ps.hr = vec2(20.0, -6.0);
        }
        Act::Play => {
            ps.hl = vec2(-24.0, -14.0);
            let s = (t * 4.4).sin();
            ps.hr = vec2(28.0 + s * 6.0, -24.0 - s * 8.0);
            ps.item = Item::Paddle;
            ps.dy = -(t * 4.4).sin().abs() * 1.5;
        }
        Act::Sip => {
            ps.hl = vec2(-24.0, -12.0);
            let up = if (t * 0.9).sin() > 0.4 { 1.0 } else { 0.0 };
            ps.hr = vec2(20.0 - up * 12.0, -18.0 - up * 34.0);
            ps.item = Item::Mug;
        }
    }
    if sits(ac) {
        ps.sit = true;
    }
    ps
}

fn limb(p: &Painter, a0: Pos2, b0: Pos2, w: f32, c: Color32) {
    p.line_segment([a0, b0], Stroke::new(w, c));
    p.circle_filled(a0, w / 2.0, c);
    p.circle_filled(b0, w / 2.0, c);
}

/// Draws a person with the hip at (cx, cy) in canvas units.
pub fn person(p: &Painter, m: &Map, cx: f32, cy: f32, sc: f32, ac: &Actor, t: f64) {
    let ps = pose(ac, t as f32);
    let k = m.k * sc;
    let oy = cy + ps.dy * sc;
    let pt = |x: f32, y: f32| m.p(cx + x * sc, oy + y * sc);
    let lk = &ac.look;
    let ink = INK;
    let outline = Stroke::new(1.3 * k, Color32::from_rgba_unmultiplied(31, 27, 46, 90));
    let jeans = Color32::from_rgb(70, 90, 138);
    let shoe = Color32::from_rgb(44, 42, 58);
    if ac.away.is_some() && !ps.sit {
        p.add(Shape::convex_polygon(ellipse(pt(0.0, 33.0), 20.0 * k, 6.0 * k), Color32::from_black_alpha(34), Stroke::NONE));
    }
    // legs
    if ps.sit {
        for hx in [-8.0, 8.0] {
            limb(p, pt(hx, 0.0), pt(hx * 1.2, 14.0), 11.0 * k, jeans);
            p.circle_filled(pt(hx * 1.2, 17.0), 5.0 * k, shoe);
        }
    } else {
        for (hx, sg) in [(-7.0_f32, ps.swing), (7.0, -ps.swing)] {
            let foot = vec2(hx + sg.sin() * 26.0, sg.cos() * 28.0);
            limb(p, pt(hx, 2.0), pt(foot.x, foot.y + 2.0), 11.0 * k, jeans);
            p.line_segment([pt(hx - 2.0, 6.0), pt(foot.x - 2.0, foot.y - 2.0)], Stroke::new(1.2 * k, a(Color32::WHITE, 0.12)));
            p.circle_filled(pt(foot.x + 1.0, foot.y + 5.0), 5.5 * k, shoe);
            p.circle_filled(pt(foot.x - 0.5, foot.y + 3.5), 1.6 * k, a(Color32::WHITE, 0.35));
        }
    }
    // torso: shaded on one side, with a hem
    let tr = Rect::from_two_pos(pt(-21.0, -46.0), pt(21.0, 5.0));
    let rad = CornerRadius::same((14.0 * k) as u8);
    let body = if ac.manager { dark(lk.shirt, 0.8) } else { lk.shirt };
    p.rect_filled(tr, rad, dark(body, 0.86));
    p.rect_filled(Rect::from_min_max(tr.min, pos2(tr.max.x - 6.0 * k, tr.max.y)), rad, body);
    p.rect_stroke(tr, rad, Stroke::new(1.3 * k, dark(body, 0.68)), StrokeKind::Inside);
    p.line_segment([pt(-17.0, 0.0), pt(17.0, 0.0)], Stroke::new(1.2 * k, a(dark(body, 0.6), 0.6)));
    if ac.manager {
        // blazer over a white shirt, gold tie
        p.add(Shape::convex_polygon(vec![pt(-8.0, -46.0), pt(8.0, -46.0), pt(0.0, -24.0)], Color32::WHITE, Stroke::NONE));
        p.add(Shape::convex_polygon(vec![pt(-2.2, -42.0), pt(2.2, -42.0), pt(1.8, -28.0), pt(0.0, -25.0), pt(-1.8, -28.0)], GOLD, Stroke::NONE));
        p.line_segment([pt(-8.0, -46.0), pt(0.0, -24.0)], Stroke::new(1.2 * k, dark(body, 0.6)));
        p.line_segment([pt(8.0, -46.0), pt(0.0, -24.0)], Stroke::new(1.2 * k, dark(body, 0.6)));
    } else {
        p.add(Shape::convex_polygon(vec![pt(-7.0, -46.0), pt(7.0, -46.0), pt(0.0, -38.0)], lk.skin, Stroke::NONE));
        // hoodie strings and a pocket
        for x in [-4.0, 4.0] {
            p.line_segment([pt(x, -40.0), pt(x * 1.1, -30.0)], Stroke::new(1.0 * k, a(Color32::WHITE, 0.7)));
        }
        let pk = Rect::from_two_pos(pt(-11.0, -16.0), pt(11.0, -6.0));
        p.rect_stroke(pk, CornerRadius::same((3.0 * k) as u8), Stroke::new(1.0 * k, a(dark(body, 0.6), 0.6)), StrokeKind::Inside);
    }
    // head
    let hx = ps.head_dx;
    let h = |x: f32, y: f32| pt(x + hx, y);
    let hc = lk.hair_c;
    if lk.hair == 3 {
        p.rect_filled(Rect::from_two_pos(h(-22.0, -72.0), h(22.0, -38.0)), CornerRadius::same((10.0 * k) as u8), hc);
    }
    if !matches!(lk.hair, 4 | 5) {
        p.circle_filled(h(0.0, -69.0), 21.5 * k, hc);
    }
    // ears
    for ex in [-18.5, 18.5] {
        p.circle_filled(h(ex, -62.0), 4.0 * k, dark(lk.skin, 0.92));
    }
    p.circle_filled(h(0.0, -64.0), 19.0 * k, lk.skin);
    p.circle_filled(h(5.0, -58.0), 12.0 * k, a(dark(lk.skin, 0.9), 0.35));
    p.circle_stroke(h(0.0, -64.0), 19.0 * k, outline);
    match lk.hair {
        0 | 3 => {
            p.add(Shape::convex_polygon(vec![h(-17.0, -72.0), h(-8.0, -82.5), h(8.0, -83.0), h(18.0, -73.0), h(6.0, -76.0), h(-6.0, -75.0)], hc, Stroke::NONE));
        }
        1 => {
            p.circle_filled(h(0.0, -90.0), 9.0 * k, hc);
            p.circle_filled(h(-2.5, -92.5), 3.0 * k, a(Color32::WHITE, 0.18));
            p.add(Shape::convex_polygon(vec![h(-17.0, -72.0), h(-8.0, -82.5), h(8.0, -83.0), h(17.0, -72.0), h(0.0, -77.0)], hc, Stroke::NONE));
        }
        2 => {
            for (x, y) in [(-16.0, -74.0), (-8.0, -83.0), (3.0, -86.0), (13.0, -80.0), (19.0, -70.0), (-20.0, -64.0), (20.0, -60.0)] {
                p.circle_filled(h(x, y), 8.5 * k, hc);
                p.circle_filled(h(x - 2.0, y - 2.5), 2.5 * k, a(Color32::WHITE, 0.14));
            }
        }
        4 => {
            p.rect_filled(Rect::from_two_pos(h(-4.5, -96.0), h(4.5, -74.0)), CornerRadius::same((3.0 * k) as u8), hc);
        }
        5 => {
            p.circle_stroke(h(0.0, -66.0), 17.0 * k, Stroke::new(1.0 * k, a(hc, 0.35)));
        }
        _ => {}
    }
    if !matches!(lk.hair, 4 | 5) {
        // shine on the hair
        p.add(Shape::line(
            (0..=6).map(|i| {
                let f = i as f32 / 6.0;
                let ang = std::f32::consts::PI * (1.15 + f * 0.35);
                h(ang.cos() * 17.0 - 2.0, -70.0 + ang.sin() * 17.0)
            }).collect(),
            Stroke::new(2.2 * k, a(Color32::WHITE, 0.28)),
        ));
    }
    let blink = (t as f32 + ac.slot as f32 * 1.3) % 4.7 < 0.12;
    for ex in [-7.0_f32, 7.0] {
        if ps.eyes_closed || blink {
            p.line_segment([h(ex - 2.5, -63.0), h(ex + 2.5, -63.0)], Stroke::new(1.5 * k, ink));
        } else {
            p.circle_filled(h(ex, -63.0), 2.6 * k, ink);
            p.circle_filled(h(ex + 0.8, -63.9), 0.9 * k, Color32::WHITE);
        }
        p.circle_filled(h(ex * 1.55, -56.5), 3.2 * k, Color32::from_rgba_unmultiplied(240, 120, 120, 70));
        p.line_segment([h(ex - 2.5, -68.5), h(ex + 2.5, -69.0)], Stroke::new(1.0 * k, a(dark(hc, 0.9), 0.7)));
    }
    if lk.glasses {
        for ex in [-7.0, 7.0] {
            p.circle_stroke(h(ex, -63.0), 5.6 * k, Stroke::new(1.5 * k, ink));
            p.line_segment([h(ex - 3.0, -65.5), h(ex - 1.0, -67.0)], Stroke::new(0.8 * k, a(Color32::WHITE, 0.7)));
        }
        p.line_segment([h(-1.4, -63.0), h(1.4, -63.0)], Stroke::new(1.5 * k, ink));
    }
    let mouth = if matches!(ac.act, Act::Done | Act::Play) {
        vec![h(-5.0, -56.0), h(0.0, -52.5), h(5.0, -56.0)]
    } else {
        vec![h(-4.0, -55.5), h(0.0, -54.0), h(4.0, -55.5)]
    };
    p.add(Shape::line(mouth, Stroke::new(1.6 * k, ink)));
    // held items in front of the body
    let r2 = CornerRadius::same((2.0 * k) as u8);
    match ps.item {
        Item::Paper => {
            let r = Rect::from_two_pos(pt(-15.0, -42.0), pt(15.0, -18.0));
            p.rect_filled(r, r2, Color32::WHITE);
            p.rect_stroke(r, r2, Stroke::new(1.0 * k, STEEL), StrokeKind::Inside);
            for li in 0..3 {
                let y = -36.0 + li as f32 * 5.5;
                p.line_segment([pt(-10.0, y), pt(9.0 - li as f32 * 4.0, y)], Stroke::new(1.3 * k, a(MUTED, 0.7)));
            }
        }
        Item::Book => {
            let r = Rect::from_two_pos(pt(-16.0, -42.0), pt(16.0, -18.0));
            p.rect_filled(r, r2, Color32::from_rgb(250, 246, 236));
            p.line_segment([pt(0.0, -42.0), pt(0.0, -18.0)], Stroke::new(1.5 * k, TEAL));
            p.rect_stroke(r, r2, Stroke::new(1.5 * k, TEAL), StrokeKind::Inside);
            for li in 0..3 {
                let y = -36.0 + li as f32 * 5.0;
                for (x0, x1) in [(-12.0, -3.0), (3.0, 12.0)] {
                    p.line_segment([pt(x0, y), pt(x1, y)], Stroke::new(0.9 * k, a(MUTED, 0.6)));
                }
            }
        }
        _ => {}
    }
    // arms with cuffs
    let sleeve = dark(body, 0.9);
    for (sx, hand) in [(-19.0, ps.hl), (19.0, ps.hr)] {
        limb(p, pt(sx, -38.0), pt(hand.x, hand.y), 10.0 * k, sleeve);
        let d = (vec2(hand.x, hand.y) - vec2(sx, -38.0)).normalized();
        let cuff = vec2(hand.x, hand.y) - d * 5.0;
        p.circle_filled(pt(cuff.x, cuff.y), 5.4 * k, dark(body, 0.75));
        p.circle_filled(pt(hand.x, hand.y), 5.0 * k, lk.skin);
    }
    let hr = ps.hr;
    match ps.item {
        Item::Mug => {
            let r = Rect::from_two_pos(pt(hr.x - 5.0, hr.y - 8.0), pt(hr.x + 5.0, hr.y + 3.0));
            p.rect_filled(r, r2, Color32::WHITE);
            p.rect_stroke(r, r2, Stroke::new(1.0 * k, STEEL), StrokeKind::Inside);
        }
        Item::Paddle => {
            p.circle_filled(pt(hr.x + 5.0, hr.y - 6.0), 7.0 * k, RED);
        }
        Item::Marker => {
            p.line_segment([pt(hr.x, hr.y), pt(hr.x + 4.0, hr.y - 9.0)], Stroke::new(3.0 * k, PRIMARY));
        }
        _ => {}
    }
}

fn overlays(p: &Painter, m: &Map, cx: f32, cy: f32, sc: f32, ac: &Actor, t: f64) {
    let k = m.k * sc;
    let pt = |x: f32, y: f32| m.p(cx + x * sc, cy + y * sc);
    let t = t as f32;
    match ac.act {
        Act::Think => {
            let c = pt(30.0, -96.0);
            let r = Rect::from_center_size(c, vec2(34.0 * k, 18.0 * k));
            p.rect_filled(r.translate(vec2(0.0, 1.5)), CornerRadius::same((9.0 * k) as u8), Color32::from_black_alpha(25));
            p.rect_filled(r, CornerRadius::same((9.0 * k) as u8), Color32::WHITE);
            p.circle_filled(pt(18.0, -82.0), 3.0 * k, Color32::WHITE);
            for i in 0..3 {
                let bob = ((t * 6.0 - i as f32 * 0.8).sin() * 0.5 + 0.5) * 3.0 * k;
                p.circle_filled(c + vec2((i as f32 - 1.0) * 8.0 * k, -bob + 1.0 * k), 2.6 * k, PRIMARY);
            }
        }
        Act::Done if ac.tt < 3.2 => {
            let s = (ac.tt * 4.0).min(1.0);
            let c = pt(28.0, -88.0);
            p.circle_filled(c, 14.0 * k * s, a(GREEN, 0.2));
            p.circle_filled(c, 12.0 * k * s, GREEN);
            p.add(Shape::line(vec![c + vec2(-5.0, 0.0) * k * s, c + vec2(-1.0, 4.0) * k * s, c + vec2(6.0, -4.0) * k * s], Stroke::new(2.5 * k, Color32::WHITE)));
        }
        Act::Error => {
            let c = pt(28.0, -88.0);
            p.circle_filled(c, 12.0 * k, RED);
            p.text(c, Align2::CENTER_CENTER, "!", bold(15.0 * k), Color32::WHITE);
        }
        Act::Rest => {
            for i in 0..3 {
                let f = (t * 0.6 + i as f32 * 0.33) % 1.0;
                let c = pt(22.0 + f * 18.0, -88.0 - f * 30.0);
                p.text(c, Align2::CENTER_CENTER, "z", bold((10.0 + f * 8.0) * k), a(PRIMARY, 1.0 - f));
            }
        }
        _ => {}
    }
    if let Some(txt) = &ac.bubble {
        let font = semi((11.5 * m.k).max(9.0));
        let g = p.layout_no_wrap(txt.clone(), font, INK);
        let c = pt(0.0, -112.0);
        let pad = vec2(10.0, 5.0) * m.k.max(0.75);
        let mut r = Rect::from_center_size(c, g.size() + pad * 2.0);
        // keep the bubble inside the building
        let (lo, hi) = (m.p(12.0, 0.0).x, m.p(988.0, 0.0).x);
        if r.left() < lo {
            r = r.translate(vec2(lo - r.left(), 0.0));
        } else if r.right() > hi {
            r = r.translate(vec2(hi - r.right(), 0.0));
        }
        let rad = CornerRadius::same((r.height() / 2.0) as u8);
        p.rect_filled(r.translate(vec2(0.0, 2.0)), rad, Color32::from_black_alpha(28));
        p.rect_filled(r, rad, Color32::WHITE);
        p.rect_stroke(r, rad, Stroke::new(1.5, light(ac.look.shirt, 0.3)), StrokeKind::Inside);
        p.add(Shape::convex_polygon(
            vec![pos2(c.x - 5.0 * m.k, r.bottom() - 1.0), pos2(c.x + 5.0 * m.k, r.bottom() - 1.0), pos2(c.x, r.bottom() + 6.0 * m.k)],
            Color32::WHITE,
            Stroke::NONE,
        ));
        p.galley(r.center() - g.size() / 2.0, g, INK);
    }
}

fn end_xy(e: End) -> (f32, f32) {
    match e {
        End::Desk(i) => {
            let (x, y) = seat(i);
            (x, y - 50.0)
        }
        End::Door => DOOR,
    }
}

fn packet(p: &Painter, m: &Map, pk: &Packet) {
    let (sx, sy) = end_xy(pk.from);
    let (ex, ey) = end_xy(pk.to);
    let lift = if pk.from == End::Door || pk.to == End::Door { 90.0 } else { 120.0 };
    let (cx, cy) = ((sx + ex) / 2.0, sy.min(ey) - lift);
    let at = |k: f32| {
        let u = 1.0 - k;
        (u * u * sx + 2.0 * u * k * cx + k * k * ex, u * u * sy + 2.0 * u * k * cy + k * k * ey)
    };
    let trail: Vec<Pos2> = (0..=12)
        .map(|i| (pk.k - i as f32 * 0.02).max(0.0))
        .map(|k| {
            let (x, y) = at(k);
            m.p(x, y)
        })
        .collect();
    p.extend(Shape::dashed_line(&trail, Stroke::new(1.5 * m.k, a(pk.col, 0.7)), 4.0 * m.k, 3.0 * m.k));
    let (x, y) = at(pk.k);
    let (x2, y2) = at((pk.k + 0.01).min(1.0));
    let mut d = vec2(x2 - x, y2 - y);
    if d.length() < 1e-4 {
        d = vec2(ex - sx, ey - sy + 1e-3);
    }
    let d = d.normalized();
    let n = vec2(-d.y, d.x);
    let c = m.p(x, y);
    let s = 11.0 * m.k;
    let nose = c + d * s;
    let tail_l = c - d * s * 0.8 + n * s * 0.75;
    let tail_r = c - d * s * 0.8 - n * s * 0.75;
    let mid = c - d * s * 0.45;
    p.add(Shape::convex_polygon(vec![nose + vec2(1.5, 3.0), tail_l + vec2(1.5, 3.0), tail_r + vec2(1.5, 3.0)], Color32::from_black_alpha(25), Stroke::NONE));
    p.add(Shape::convex_polygon(vec![nose, tail_l, mid], Color32::WHITE, Stroke::new(1.3 * m.k, pk.col)));
    p.add(Shape::convex_polygon(vec![nose, mid, tail_r], light(pk.col, 0.75), Stroke::new(1.3 * m.k, pk.col)));
}

/// Head-and-shoulders avatar for lists.
pub fn avatar(p: &Painter, rect: Rect, look: Look, manager: bool, t: f64) {
    let r = rect.width().min(rect.height()) / 2.0;
    p.circle_filled(rect.center(), r, light(look.shirt, 0.78));
    let k = rect.height() / 84.0;
    let m = Map { o: rect.center() + vec2(0.0, 60.0 * k), k };
    let ac = Actor { slot: 0, name: String::new(), look, act: Act::Idle, tt: 0.0, away: None, place: None, bubble: None, selected: false, skill_cols: vec![], manager };
    person(&p.with_clip_rect(rect), &m, 0.0, 0.0, 1.0, &ac, t);
}

/// Seated preview used in the hire dialog.
pub fn preview(p: &Painter, rect: Rect, look: Look, name: &str, skill_cols: Vec<Color32>, manager: bool, t: f64) {
    p.rect_filled(rect, CornerRadius::same(12), WOOD);
    let k = (rect.width() / 150.0).min(rect.height() / 165.0);
    let m = Map { o: rect.center() + vec2(0.0, -10.0 * k), k };
    let ac = Actor { slot: 0, name: name.to_string(), look, act: Act::Idle, tt: 0.0, away: None, place: None, bubble: None, selected: false, skill_cols, manager };
    let pc = p.with_clip_rect(rect);
    chair(&pc, &m, 0.0, 0.0, true, Some(ac.look.shirt));
    person(&pc, &m, 0.0, 0.0, S, &ac, t);
    desk_at(&pc, &m, 0.0, 0.0, 0, Some(&ac), t);
}
