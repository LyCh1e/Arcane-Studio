#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Agent Studio: create AI agents, give them skills from your own library, and watch them work.

mod api;
mod data;
mod export;
mod project;
mod scene;

use api::{Ev, Outcome, Req};
use data::{Agent, Msg, Office, Skill, Store};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, Key,
    KeyboardShortcut, Layout, Margin, Modifiers, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Theme,
    Pos2, Shape, Vec2, pos2, vec2,
};
use scene::{AMBER, GOLD, GREEN, RED, TEAL};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// The colors of the panels, cards and text, in light and dark mode.
struct Pal {
    /// Behind the canvas.
    bg: Color32,
    panel: Color32,
    /// Cards and windows.
    surface: Color32,
    card: Color32,
    /// Text fields.
    field: Color32,
    line: Color32,
    ink: Color32,
    muted: Color32,
    primary: Color32,
    brand: Color32,
    button: Color32,
    hover: Color32,
    /// Tints mix toward this.
    base: Color32,
}

const LIGHT: Pal = Pal {
    bg: Color32::from_rgb(243, 240, 234),
    panel: Color32::WHITE,
    surface: Color32::WHITE,
    card: Color32::from_rgb(250, 248, 245),
    field: Color32::from_rgb(251, 250, 248),
    line: Color32::from_rgb(232, 226, 218),
    ink: Color32::from_rgb(31, 27, 46),
    muted: Color32::from_rgb(108, 104, 124),
    primary: Color32::from_rgb(98, 58, 184),
    brand: Color32::from_rgb(45, 18, 78),
    button: Color32::from_rgb(244, 241, 236),
    hover: Color32::from_rgb(238, 234, 248),
    base: Color32::WHITE,
};

const DARK: Pal = Pal {
    bg: Color32::from_rgb(20, 19, 27),
    panel: Color32::from_rgb(28, 26, 37),
    surface: Color32::from_rgb(37, 34, 48),
    card: Color32::from_rgb(33, 31, 43),
    field: Color32::from_rgb(23, 22, 31),
    line: Color32::from_rgb(56, 52, 72),
    ink: Color32::from_rgb(236, 233, 245),
    muted: Color32::from_rgb(160, 155, 180),
    primary: Color32::from_rgb(146, 112, 236),
    brand: Color32::from_rgb(222, 210, 255),
    button: Color32::from_rgb(45, 42, 58),
    hover: Color32::from_rgb(58, 50, 84),
    base: Color32::from_rgb(28, 26, 37),
};

static DARK_ON: AtomicBool = AtomicBool::new(false);

fn pal() -> &'static Pal {
    if DARK_ON.load(Ordering::Relaxed) {
        &DARK
    } else {
        &LIGHT
    }
}
fn ink() -> Color32 {
    pal().ink
}
fn muted() -> Color32 {
    pal().muted
}
fn panel() -> Color32 {
    pal().panel
}
fn surface() -> Color32 {
    pal().surface
}
fn card_bg() -> Color32 {
    pal().card
}
fn line() -> Color32 {
    pal().line
}
fn primary() -> Color32 {
    pal().primary
}
fn brand() -> Color32 {
    pal().brand
}
/// A color for text on a tinted background: as is in light mode, brighter in dark mode.
fn fg(c: Color32) -> Color32 {
    if DARK_ON.load(Ordering::Relaxed) {
        scene::light(c, 0.42)
    } else {
        c
    }
}

/// A deeper shade for text on a pale tint; in dark mode a brighter one.
fn deep(c: Color32, k: f32) -> Color32 {
    if DARK_ON.load(Ordering::Relaxed) {
        scene::light(c, 0.5)
    } else {
        scene::dark(c, k)
    }
}

/// A pale version of a color for backgrounds: toward white in light mode, toward the panel
/// color in dark mode. `k` is how far (0 = the color itself, 1 = the background).
fn tint(c: Color32, k: f32) -> Color32 {
    let b = pal().base;
    let f = |v: u8, t: u8| (v as f32 + (t as f32 - v as f32) * k) as u8;
    Color32::from_rgb(f(c.r(), b.r()), f(c.g(), b.g()), f(c.b(), b.b()))
}
const NAMES: [&str; 24] = [
    "Ada", "Milo", "Rui", "Noor", "Juno", "Kofi", "Lena", "Ines", "Tomas", "Yuki", "Sami", "Bea", "Omar", "Priya", "Leo",
    "Mei", "Ravi", "Zoe", "Hugo", "Asha", "Finn", "Lina", "Theo", "Nia",
];
const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Agent Studio")
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([980.0, 640.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON) {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Agent Studio", opts, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Idle,
    Reading,
    Thinking,
    Typing,
    Done,
    Error,
}

#[derive(Clone)]
struct From {
    name: String,
    role: String,
    text: String,
    /// True when this comes from a manager's plan rather than a teammate's finished work.
    assign: bool,
}

#[derive(Clone)]
struct Start {
    task: String,
    from: Option<From>,
    depth: u8,
    chat: bool,
    /// Started from the message bar: the result is posted back there.
    msg: bool,
}

/// Who a message from the message bar goes to.
#[derive(Clone, PartialEq)]
enum MsgTo {
    All,
    Office(String),
    Agent(String),
}

struct Rt {
    phase: Phase,
    t0: f64,
    run: u64,
    busy: bool,
    chat: bool,
    text: String,
    result: Option<Result<Outcome, String>>,
    cancel: Arc<AtomicBool>,
    from: Option<String>,
    depth: u8,
    err: String,
    finished: bool,
    pending: Option<Start>,
    /// Until this time, a newly hired agent says hello.
    hello: f64,
    /// Post the result to the message bar.
    msg: bool,
    /// What this run was started with, so pausing the office can pick it up again.
    start: Option<Start>,
}

impl Default for Rt {
    fn default() -> Self {
        Rt {
            phase: Phase::Idle,
            t0: 0.0,
            run: 0,
            busy: false,
            chat: false,
            text: String::new(),
            result: None,
            cancel: Arc::new(AtomicBool::new(false)),
            from: None,
            depth: 0,
            err: String::new(),
            finished: false,
            pending: None,
            hello: 0.0,
            msg: false,
            start: None,
        }
    }
}

/// Size of an agent's node on the canvas, at 100% zoom.
const NODE: Vec2 = vec2(236.0, 76.0);

/// What an office's toggle button shows.
#[derive(Clone, Copy, PartialEq)]
enum Toggle {
    Start,
    Pause,
    Continue,
}

/// Node and room positions on the canvas.
struct Places {
    nodes: HashMap<String, Pos2>,
    frames: Vec<(String, egui::Rect)>,
}

/// What a drag on the canvas is doing.
#[derive(Clone, PartialEq)]
enum CDrag {
    Pan,
    Node(String),
    Room(String),
    /// Drawing a hand-off arrow from this agent.
    Wire(String),
    /// Drawing a link from this room.
    RoomWire(String),
}

/// Something the canvas does once it's drawn.
enum CAct {
    Select(String),
    Office(String),
    Hire(String),
    MoveNode(String, Vec2),
    MoveRoom(String, Vec2),
    Wire(String, String),
    Cut(String, String),
    Link(String, String),
    Skill(String, String),
    Toggle(String, Toggle),
}

struct Flight {
    from_id: String,
    to_id: String,
    t0: f64,
    col: Color32,
    payload: From,
    task: Option<String>,
    depth: u8,
    msg: bool,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Task,
    Chat,
}

#[derive(PartialEq, Clone, Copy)]
enum Side {
    Team,
    Skills,
    Outputs,
}

/// An output open in the viewer window.
struct Viewer {
    path: std::path::PathBuf,
    name: String,
    text: String,
    code: bool,
    note: String,
}

struct Dialog {
    editing: Option<String>,
    draft: Agent,
    search: String,
    cat: Option<String>,
    /// "+ Add skills" was pressed.
    pick: bool,
}

/// Drag-and-drop payload: a skill id.
struct SkillDrag(String);

struct App {
    store: Store,
    office: String,
    skills: Vec<Skill>,
    skills_note: String,
    rt: HashMap<String, Rt>,
    sel: Option<String>,
    tab: Tab,
    tx: Sender<Ev>,
    rx: Receiver<Ev>,
    next_run: u64,
    flights: Vec<Flight>,
    dirty: bool,
    last_save: f64,
    save_err: Option<String>,
    dialog: Option<Dialog>,
    settings_open: bool,
    /// The connected second brain, once its notes are read.
    brain: Option<Arc<data::Brain>>,
    /// Notes being read in the background: (folder, result).
    brain_rx: Option<Receiver<(String, Result<data::Brain, String>)>>,
    brain_note: String,
    server_open: bool,
    /// Paused offices, with the work held until they continue: (agent id, what to start).
    paused: HashMap<String, Vec<(String, Start)>>,
    pan: Vec2,
    zoom: f32,
    drag: Option<CDrag>,
    canvas_note: Option<(String, f64)>,
    /// The canvas keeps every room in view until you pan or zoom yourself.
    canvas_auto: bool,
    msg_to: MsgTo,
    msg_text: String,
    msg_open: bool,
    /// Put the cursor in the message box on the next frame.
    msg_focus: bool,
    /// How many messages had been seen when the history was last open.
    msg_seen: usize,
    /// Test search in the second brain window.
    brain_query: String,
    chat_input: String,
    deleted: Option<(Agent, f64)>,
    rng: u64,
    logo: Option<egui::TextureHandle>,
    /// Result of the last "Load models" per provider.
    model_notes: HashMap<String, String>,
    /// Where each subscription tool (Claude Code, Codex, Gemini CLI) was found, if anywhere.
    clis: HashMap<String, Option<std::path::PathBuf>>,
    side_tab: Side,
    /// A short message in the top bar, until the given time.
    toast: Option<(String, f64)>,
    outputs: Vec<data::OutFile>,
    outputs_at: f64,
    proj_files: Vec<project::Entry>,
    out_note: String,
    viewer: Option<Viewer>,
    /// An office waiting for you to pick its project folder, with the tasks held until then.
    ask_folder: Option<(String, Vec<(String, Start)>)>,
    folder_note: String,
}

fn new_id(salt: u64) -> String {
    format!("{:x}{:04x}", data::now_secs(), salt % 0xffff)
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        setup_style(ctx);
        let mut store = data::load();
        ctx.set_theme(theme_pref(&store.settings.theme));
        if store.offices.is_empty() {
            store.offices.push(Office { id: "hq".into(), name: "HQ".into(), color: 0, ..Default::default() });
        }
        store.offices.truncate(data::MAX_OFFICES);
        let ids: Vec<String> = store.offices.iter().map(|o| o.id.clone()).collect();
        for o in store.offices.iter_mut() {
            let me = o.id.clone();
            o.links.retain(|l| ids.contains(l) && *l != me);
        }
        let first = store.offices[0].id.clone();
        // every agent belongs to a real office and has its own desk there
        let mut used: Vec<(String, usize)> = vec![];
        let mut keep = vec![];
        for mut a in std::mem::take(&mut store.agents) {
            if !store.offices.iter().any(|o| o.id == a.office) {
                a.office = first.clone();
            }
            if a.slot > 7 || used.contains(&(a.office.clone(), a.slot)) {
                match (0..8).find(|i| !used.contains(&(a.office.clone(), *i))) {
                    Some(s) => a.slot = s,
                    None => continue,
                }
            }
            used.push((a.office.clone(), a.slot));
            keep.push(a);
        }
        store.agents = keep;
        let logo = eframe::icon_data::from_png_bytes(ICON).ok().map(|ic| {
            let img = egui::ColorImage::from_rgba_unmultiplied([ic.width as usize, ic.height as usize], &ic.rgba);
            ctx.load_texture("logo", img, egui::TextureOptions::LINEAR)
        });
        let (tx, rx) = channel();
        let mut app = App {
            store,
            office: first,
            skills: vec![],
            skills_note: String::new(),
            model_notes: HashMap::new(),
            clis: Self::detect_clis(),
            side_tab: Side::Team,
            toast: None,
            outputs: vec![],
            outputs_at: -100.0,
            proj_files: vec![],
            out_note: String::new(),
            viewer: None,
            ask_folder: None,
            folder_note: String::new(),
            rt: HashMap::new(),
            sel: None,
            tab: Tab::Task,
            tx,
            rx,
            next_run: 0,
            flights: vec![],
            dirty: false,
            last_save: 0.0,
            save_err: None,
            dialog: None,
            settings_open: false,
            brain: None,
            brain_rx: None,
            brain_note: String::new(),
            server_open: false,
            paused: HashMap::new(),
            pan: Vec2::ZERO,
            zoom: 1.0,
            drag: None,
            canvas_note: None,
            canvas_auto: true,
            msg_to: MsgTo::All,
            msg_text: String::new(),
            msg_open: false,
            msg_focus: false,
            msg_seen: 0,
            brain_query: String::new(),
            chat_input: String::new(),
            deleted: None,
            rng: data::now_secs() | 1,
            logo,
        };
        // Older versions had one model and effort for everyone; agents now carry their own.
        let (dm, de) = (app.store.settings.model.clone(), app.store.settings.effort.clone());
        for a in app.store.agents.iter_mut().filter(|a| a.provider.is_empty() || a.provider == "anthropic") {
            if a.model.trim().is_empty() {
                a.model = dm.clone();
            }
            if a.effort.trim().is_empty() {
                a.effort = de.clone();
            }
        }
        // Skills and Outputs now live next to the program; bring over what was in the old folders
        app.msg_seen = app.store.messages.len();
        let moved = data::move_to_app_home();
        if moved > 0 {
            app.toast = Some((format!("Copied {moved} file{} into {} and {}.", if moved == 1 { "" } else { "s" }, data::short_path(&data::skills_dir()), data::short_path(&data::outputs_dir())), f64::NAN));
        }
        app.reload_skills();
        let dir = app.store.settings.brain_dir.clone();
        if !dir.trim().is_empty() {
            app.read_brain(dir);
        }
        app
    }

    /// Reads the second brain's notes in the background.
    fn read_brain(&mut self, dir: String) {
        let (tx, rx) = channel();
        self.brain_rx = Some(rx);
        self.brain_note = "Reading notes...".into();
        std::thread::spawn(move || {
            let r = data::index_brain(std::path::Path::new(&dir));
            let _ = tx.send((dir, r));
        });
    }

    /// Ingesting new data into the second brain: the task names /wiki-ingest or /autoresearch,
    /// or the agent has one of those skills loaded. The node then says "Ingesting".
    fn ingests(&self, a: &Agent, task: &str) -> bool {
        let hit = |s: &str| {
            let l = s.to_lowercase();
            l.contains("wiki-ingest") || l.contains("autoresearch")
        };
        hit(task) || a.skills.iter().any(|id| hit(id) || self.skill(id).map(|k| hit(&k.name)).unwrap_or(false))
    }

    fn uses_brain(&self, a: &Agent) -> bool {
        self.brain.is_some() && !a.no_brain
    }

    fn brain_name(&self) -> String {
        self.brain.as_ref().and_then(|b| b.root.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Second brain".into())
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % 10_000) as f32 / 10_000.0
    }

    fn reload_skills(&mut self) {
        self.skills = data::library();
        if self.skills_note.is_empty() || !self.skills_note.starts_with("Added") {
            self.skills_note = if self.skills.is_empty() {
                "Your skill library is empty. Add skills in the Skills tab, or drop SKILL.md files or skill folders onto the window.".into()
            } else {
                format!("{} skill{} in your library.", self.skills.len(), if self.skills.len() == 1 { "" } else { "s" })
            };
        }
    }

    /// Copies skills into the library and says what happened.
    fn import(&mut self, paths: Vec<std::path::PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let (added, problems) = data::import_skills(&paths);
        let mut note = match added.len() {
            0 => String::new(),
            1 => format!("Added {} to your library.", added[0]),
            n => format!("Added {n} skills to your library."),
        };
        if !problems.is_empty() {
            if !note.is_empty() {
                note.push(' ');
            }
            note.push_str(&problems.join(". "));
        }
        self.skills_note = note.clone();
        self.toast = Some((note, f64::NAN));
        self.reload_skills();
    }

    /// Asks for skill files (or a folder of skills) with the system file picker.
    fn pick_skills(&mut self, folder: bool) {
        let d = rfd::FileDialog::new().set_title("Add skills to your library");
        let picked = if folder {
            d.pick_folder().map(|f| vec![f]).unwrap_or_default()
        } else {
            d.add_filter("Skill (Markdown)", &["md"]).pick_files().unwrap_or_default()
        };
        self.import(picked);
    }

    /// The saved key for a provider, or its environment variable.
    fn key_for(&self, provider: &str) -> String {
        let p = data::provider(provider);
        let saved = if p.key == "anthropic" { self.store.settings.api_key.clone() } else { self.store.settings.keys.get(p.key).cloned().unwrap_or_default() };
        let k = saved.trim().to_string();
        if k.is_empty() && !p.env.is_empty() {
            std::env::var(p.env).unwrap_or_default().trim().to_string()
        } else {
            k
        }
    }

    fn detect_clis() -> HashMap<String, Option<std::path::PathBuf>> {
        data::PROVIDERS.iter().filter(|p| !p.cli.is_empty()).map(|p| (p.key.to_string(), data::find_cli(p.cli))).collect()
    }

    fn is_cli(provider: &str) -> bool {
        !data::provider(provider).cli.is_empty()
    }

    /// Providers that pick from the built-in Claude model list.
    fn claude_models(provider: &str) -> bool {
        provider == "anthropic" || provider == "claude-code"
    }

    fn base_for(&self, provider: &str) -> String {
        let p = data::provider(provider);
        if p.key == "ollama" && !self.store.settings.ollama_url.trim().is_empty() {
            self.store.settings.ollama_url.trim().to_string()
        } else {
            p.base.to_string()
        }
    }

    /// Whether agents on this provider make real calls (otherwise they run the demo).
    /// Ollama needs no key, so it counts once its models have been loaded.
    fn ready(&self, provider: &str) -> bool {
        let p = data::provider(provider);
        if p.key == "ollama" {
            self.store.settings.models.get("ollama").map(|m| !m.is_empty()).unwrap_or(false)
        } else if !p.cli.is_empty() {
            self.clis.get(p.key).map(|c| c.is_some()).unwrap_or(false)
        } else {
            !self.key_for(p.key).is_empty()
        }
    }

    fn provider_of(a: &Agent) -> &'static str {
        data::provider(if a.provider.is_empty() { "anthropic" } else { &a.provider }).key
    }

    fn load_models(&mut self, provider: &str, ctx: &egui::Context) {
        self.model_notes.insert(provider.to_string(), "Loading...".into());
        api::list_models(provider.to_string(), self.base_for(provider), self.key_for(provider), self.tx.clone(), ctx.clone());
    }

    fn skill(&self, id: &str) -> Option<&Skill> {
        self.skills.iter().find(|s| s.id == id)
    }

    fn skill_cols(&self, a: &Agent) -> Vec<Color32> {
        a.skills.iter().map(|id| scene::cat_color(self.skill(id).map(|s| s.cat.as_str()).unwrap_or(""))).collect()
    }

    fn agent(&self, id: &str) -> Option<&Agent> {
        self.store.agents.iter().find(|a| a.id == id)
    }

    fn agent_mut(&mut self, id: &str) -> Option<&mut Agent> {
        self.store.agents.iter_mut().find(|a| a.id == id)
    }

    /// The office's project folder, when one is linked and still there.
    fn folder_of(&self, office: &str) -> Option<std::path::PathBuf> {
        self.office_ref(office).map(|o| std::path::PathBuf::from(o.folder.trim())).filter(|p| !p.as_os_str().is_empty() && p.is_dir())
    }

    fn office_ref(&self, id: &str) -> Option<&Office> {
        self.store.offices.iter().find(|o| o.id == id)
    }

    fn cur_office(&self) -> &Office {
        self.office_ref(&self.office).unwrap_or(&self.store.offices[0])
    }

    fn accent(&self, id: &str) -> Color32 {
        scene::ACCENTS[self.office_ref(id).map(|o| o.color).unwrap_or(0) % scene::ACCENTS.len()]
    }

    /// Offices connected to this one.
    fn linked(&self, office: &str) -> Vec<&Office> {
        let links = self.office_ref(office).map(|o| o.links.clone()).unwrap_or_default();
        self.store.offices.iter().filter(|o| links.contains(&o.id)).collect()
    }

    /// Agents in this office and its connected offices.
    fn reach(&self, office: &str) -> Vec<&Agent> {
        let links = self.office_ref(office).map(|o| o.links.clone()).unwrap_or_default();
        self.store.agents.iter().filter(|a| a.office == office || links.contains(&a.office)).collect()
    }

    fn office_name(&self, id: &str) -> String {
        self.office_ref(id).map(|o| o.name.clone()).unwrap_or_default()
    }

    fn set_link(&mut self, a: &str, b: &str, on: bool) {
        for (x, y) in [(a, b), (b, a)] {
            if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == x) {
                o.links.retain(|l| l != y);
                if on {
                    o.links.push(y.to_string());
                }
            }
        }
        self.dirty = true;
    }

    fn crew(&self, office: &str) -> Vec<&Agent> {
        self.store.agents.iter().filter(|a| a.office == office).collect()
    }

    fn is_manager(a: &Agent) -> bool {
        a.kind == "manager"
    }

    fn free_slot(&self, office: &str, pref: Option<usize>) -> Option<usize> {
        let taken = |i: usize| self.store.agents.iter().any(|a| a.office == office && a.slot == i);
        pref.filter(|&p| p < 8 && !taken(p)).or_else(|| (0..8).find(|&i| !taken(i)))
    }

    fn new_agent(&mut self, kind_key: &str) -> Agent {
        let k = data::kind(kind_key);
        let n = self.store.agents.len();
        let salt = (self.rand() * 60000.0) as u64 + n as u64;
        let name = NAMES
            .iter()
            .find(|nm| !self.store.agents.iter().any(|a| a.name == **nm))
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("Agent {}", n + 1));
        let mut a = Agent {
            id: new_id(salt),
            name,
            kind: k.key.into(),
            role: k.role.into(),
            ins: k.ins.into(),
            shirt: data::SHIRTS[n % data::SHIRTS.len()],
            skin: data::SKINS[(n * 2) % data::SKINS.len()],
            hair: (n % 5) as u8,
            hair_c: data::HAIRC[n % data::HAIRC.len()],
            visor: n % 3 == 1,
            office: self.office.clone(),
            slot: self.free_slot(&self.office, None).unwrap_or(0),
            web: k.web,
            skills: k.skills.iter().filter(|s| self.skill(s).is_some()).map(|s| s.to_string()).collect(),
            created: data::now_secs(),
            model: self.store.settings.model.clone(),
            effort: self.store.settings.effort.clone(),
            ..Default::default()
        };
        (a.hat, a.specs, a.item) = data::outfit(k.key);
        // start new hires on a provider that works: Claude's API if set up, else the first ready one
        if !self.ready("anthropic") {
            if let Some(p) = data::PROVIDERS.iter().find(|p| self.ready(p.key)) {
                a.provider = p.key.to_string();
                if !Self::claude_models(p.key) {
                    a.model = if Self::is_cli(p.key) { String::new() } else { self.store.settings.models.get(p.key).and_then(|m| m.first().cloned()).unwrap_or_default() };
                }
            }
        }
        a
    }

    fn hire(&mut self, a: Agent) -> String {
        let id = a.id.clone();
        self.store.agents.push(a);
        id
    }

    /// A manager hires a teammate into a free place in their office. Returns the new agent's id and name.
    fn hire_for(&mut self, mgr: &Agent, name: &str, role: &str, now: f64) -> Option<(String, String)> {
        let slot = self.free_slot(&mgr.office, None)?;
        let k = data::kind_for_role(role);
        let mut a = self.new_agent(k.key);
        let nm = name.trim();
        if !nm.is_empty() && nm.chars().count() <= 24 && !self.store.agents.iter().any(|x| x.name.eq_ignore_ascii_case(nm)) {
            a.name = nm.to_string();
        }
        if k.key == "custom" {
            let r: String = role.trim().chars().take(30).collect();
            let mut c = r.chars();
            a.role = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_else(|| "Generalist".into());
            a.ins = format!("You are the team's {}. Do the work you are given carefully and clearly, from that point of view.", a.role.to_lowercase());
        }
        a.office = mgr.office.clone();
        a.slot = slot;
        a.provider = mgr.provider.clone();
        a.model = mgr.model.clone();
        a.effort = mgr.effort.clone();
        let (id, nm) = (a.id.clone(), a.name.clone());
        self.store.agents.push(a);
        self.rt.entry(id.clone()).or_default().hello = now + 4.0;
        self.dirty = true;
        Some((id, nm))
    }

    fn free_desks(&self, office: &str) -> usize {
        8usize.saturating_sub(self.crew(office).len())
    }

    fn starter_crew(&mut self) {
        let mut ids = vec![];
        for k in ["manager", "researcher", "writer", "editor"] {
            if self.crew(&self.office.clone()).len() >= 8 {
                break;
            }
            let a = self.new_agent(k);
            ids.push(self.hire(a));
        }
        if ids.len() == 4 {
            let (r, w, e) = (ids[1].clone(), ids[2].clone(), ids[3].clone());
            if let Some(x) = self.agent_mut(&r) {
                x.handoffs = vec![w.clone()];
            }
            if let Some(x) = self.agent_mut(&w) {
                x.handoffs = vec![e];
            }
        }
        let oid = self.office.clone();
        if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == oid) {
            if o.project.trim().is_empty() {
                o.project = "A friendly 250-word blog post for cafe owners on practical ways to cut their energy bill.".into();
            }
        }
        self.sel = ids.first().cloned();
        self.dirty = true;
    }

    fn add_office(&mut self) {
        let n = self.store.offices.len();
        if n >= data::MAX_OFFICES {
            return;
        }
        let used: Vec<usize> = self.store.offices.iter().map(|o| o.color).collect();
        let color = (0..scene::ACCENTS.len()).find(|c| !used.contains(c)).unwrap_or(n);
        let salt = (self.rand() * 60000.0) as u64;
        let o = Office { id: new_id(salt), name: format!("Office {}", n + 1), color, ..Default::default() };
        self.office = o.id.clone();
        self.store.offices.push(o);
        self.select(None);
        self.dirty = true;
    }

    // ---------- prompts ----------

    fn system_for(&self, a: &Agent, chat: bool, fmt: &str, task: &str) -> String {
        let office = self.office_ref(&a.office);
        let mut s = format!("You are {}, the {} on a small AI team in Agent Studio. {}\n", a.name, a.role, a.ins);
        if let Some(o) = office.filter(|o| !o.project.trim().is_empty()) {
            s.push_str(&format!("\nYour office, {}, is working on this project: {}\n", o.name, o.project.trim()));
        }
        let linked = self.linked(&a.office);
        if !linked.is_empty() {
            s.push_str("\nYour office is connected to other offices working on the same overall project, each on a different aspect, in parallel:\n");
            for o in &linked {
                let team: Vec<String> = self.crew(&o.id).iter().map(|t| format!("{} ({})", t.name, t.role)).collect();
                s.push_str(&format!(
                    "- {}: {}. Team: {}\n",
                    o.name,
                    if o.project.trim().is_empty() { "no aspect written down yet" } else { o.project.trim() },
                    if team.is_empty() { "nobody yet".to_string() } else { team.join(", ") }
                ));
            }
            let mut notes = String::new();
            for t in self.store.agents.iter().filter(|t| linked.iter().any(|o| o.id == t.office) && !t.out.trim().is_empty()) {
                let body: String = t.out.chars().take(900).collect();
                let more = if t.out.chars().count() > 900 { " [...]" } else { "" };
                notes.push_str(&format!("\n<work from=\"{}\" role=\"{}\" office=\"{}\">\n{}{}\n</work>\n", t.name, t.role, self.office_name(&t.office), body, more));
                if notes.len() > 6000 {
                    break;
                }
            }
            if !notes.is_empty() {
                s.push_str("\nLatest work from the connected offices. Build on it, avoid duplicating it, and point out anything that conflicts with your part:\n");
                s.push_str(&notes);
            }
        }
        if !a.skills.is_empty() {
            s.push_str("\nYou have these skills loaded from the team's skill library. Apply each one where it fits the work. You cannot read files, run commands or open the user's vault, so apply each skill's method to the material in this conversation, and say briefly when a step needs access you lack.\n");
            for id in &a.skills {
                if let Some(sk) = self.skill(id) {
                    match &sk.body {
                        Some(b) => s.push_str(&format!("\n<skill name=\"{}\">\n{}\n</skill>\n", sk.name, b)),
                        None => s.push_str(&format!("\n<skill name=\"{}\">{}</skill>\n", sk.name, sk.desc)),
                    }
                }
            }
        }
        if Self::is_manager(a) {
            let team: Vec<&Agent> = self.reach(&a.office).into_iter().filter(|t| t.id != a.id && !Self::is_manager(t)).collect();
            let free = self.free_desks(&a.office);
            let can_hire = !a.no_hire && free > 0;
            if team.is_empty() {
                s.push_str("\nYour office has no other agents yet.\n");
            } else {
                s.push_str("\nYour team:\n");
                for t in &team {
                    let to: Vec<String> = t.handoffs.iter().filter_map(|h| self.agent(h)).map(|h| h.name.clone()).collect();
                    let feeds = if to.is_empty() { String::new() } else { format!(" When done, their work passes to {} automatically.", to.join(" and ")) };
                    let wh = if t.office != a.office { format!(", in {}", self.office_name(&t.office)) } else { String::new() };
                    s.push_str(&format!("- {} ({}{}): {}{}\n", t.name, t.role, wh, t.ins, feeds));
                }
            }
            if !chat {
                if !team.is_empty() && !linked.is_empty() {
                    s.push_str("\nPeople in connected offices are listed too. Assign them work only when it belongs to their office's aspect; their own manager may also be planning, so keep it complementary.\n");
                }
                if can_hire {
                    let roles: Vec<&str> = data::KINDS.iter().filter(|k| k.key != "manager" && k.key != "custom").map(|k| k.role).collect();
                    s.push_str(&format!(
                        "\nYou may hire new teammates when the project needs a role nobody on the team covers. Your office has room for {free} more agent{}; hire at most {} this time, and don't hire for work the team can already do. For each hire, add a line in exactly this form:\nHIRE Name: Role\nUse a short first name nobody on the team has. Roles that come with ready instructions: {}. Any other role title works too. Then give each new hire work with an ASSIGN line, like anyone else.\n",
                        if free == 1 { "" } else { "s" },
                        free.min(3),
                        roles.join(", ")
                    ));
                } else if team.is_empty() {
                    s.push_str("\nYou can't hire right now, so write the plan and say who the office would need.\n");
                }
                if !team.is_empty() || can_hire {
                    s.push_str("\nWrite a short plan in plain text. Then end with one line for each teammate you are giving work to, in exactly this form:\nASSIGN Name: what they should do, in one or two sentences\nA teammate who receives work from another teammate gets it automatically; you can still ASSIGN them a line, and it becomes their instructions for when that work arrives.\n");
                }
            }
        }
        if let Some(dir) = self.folder_of(&a.office) {
            let prefer: Vec<String> = a.changes.iter().map(|c| c.rel.clone()).collect();
            s.push_str(&format!("\nYour office's project folder, shared by everyone in it. {}\n", if chat { "You can read it but not change it while chatting." } else { "Read what's there before writing, and build on it." }));
            s.push_str(&project::context(&dir, task, &prefer, if chat { 8_000 } else { 60_000 }));
        }
        if chat {
            if !a.out.is_empty() {
                s.push_str(&format!("\nYour most recent finished work:\n\"\"\"\n{}\n\"\"\"\n", a.out));
            }
            if !a.task.is_empty() {
                s.push_str(&format!("\nYour current task: {}\n", a.task));
            }
            s.push_str("\nYou are chatting with the person who runs the company. Reply in character, conversationally and briefly, in plain text.");
        } else {
            s.push('\n');
            s.push_str(&export::prompt_for(fmt, self.folder_of(&a.office).is_some()));
        }
        s
    }

    fn task_msg(task: &str, from: &Option<From>) -> String {
        let mut m = String::new();
        if let Some(f) = from {
            if f.assign {
                m.push_str(&format!("Your manager {} shared the plan:\n\"\"\"\n{}\n\"\"\"\n\n", f.name, f.text));
            } else {
                m.push_str(&format!("Your teammate {} ({}) handed you their finished work:\n\"\"\"\n{}\n\"\"\"\n\n", f.name, f.role, f.text));
            }
        }
        let t = if !task.trim().is_empty() {
            task.trim().to_string()
        } else if from.is_some() {
            "Do your part with the work above, following your role.".into()
        } else {
            "Introduce yourself and say what you can do.".into()
        };
        m.push_str(&format!("{}: {t}", if from.as_ref().map(|f| f.assign).unwrap_or(false) { "Your assignment" } else { "Your task" }));
        m
    }

    fn demo_text(&self, a: &Agent, task: &str) -> String {
        if Self::is_manager(a) {
            let team: Vec<&Agent> = self.crew(&a.office).into_iter().filter(|t| t.id != a.id && !Self::is_manager(t)).collect();
            let mut s = format!(
                "Demo plan: no API key is set, so {} is showing how a manager splits work.\n\nProject: {}\n\nAdd your Anthropic API key in Settings for a real plan.\n",
                a.name,
                if task.is_empty() { "the office project" } else { task }
            );
            if team.is_empty() && !a.no_hire && self.free_desks(&a.office) >= 2 {
                let mut free = NAMES.iter().filter(|n| !self.store.agents.iter().any(|x| x.name == **n));
                if let (Some(r), Some(w)) = (free.next(), free.next()) {
                    s.push_str(&format!(
                        "\nThe office has nobody to do the work yet, so I'm hiring.\nHIRE {r}: Researcher\nHIRE {w}: Writer\nASSIGN {r}: Gather the key facts for the project.\nASSIGN {w}: Draft the piece from the brief."
                    ));
                }
            }
            for t in team {
                s.push_str(&format!("\nASSIGN {}: Do the {} part of the project.", t.name, t.role.to_lowercase()));
            }
            return s;
        }
        format!(
            "Demo output: no API key is set, so {} is showing what a run looks like.\n\nAdd your Anthropic API key in Settings to have {} do real work on:\n\"{}\"\n\nSkills loaded: {}",
            a.name,
            a.name,
            if task.is_empty() { "their standing task" } else { task },
            if a.skills.is_empty() { "none".to_string() } else { a.skills.join(", ") }
        )
    }

    // ---------- runs ----------

    fn start(&mut self, ctx: &egui::Context, now: f64, id: &str, mut s: Start) {
        let Some(a) = self.agent(id).cloned() else { return };
        // a paused office holds new work until it continues (chats still go through)
        if !s.chat {
            if let Some(held) = self.paused.get_mut(&a.office) {
                held.push((id.to_string(), s));
                return;
            }
        }
        if !s.chat {
            let ask = self.office_ref(&a.office).map(|o| o.folder.trim().is_empty() && !o.folder_asked).unwrap_or(false);
            if ask {
                match self.ask_folder.as_mut() {
                    Some((oid, held)) if *oid == a.office => {
                        held.push((id.to_string(), s));
                        return;
                    }
                    // another office is asking first; this task uses Outputs this time
                    Some(_) => {}
                    None => {
                        self.ask_folder = Some((a.office.clone(), vec![(id.to_string(), s)]));
                        self.folder_note.clear();
                        return;
                    }
                }
            }
        }
        let rt = self.rt.entry(id.to_string()).or_default();
        if rt.busy {
            return;
        }
        if Self::is_manager(&a) && !s.chat && s.task.trim().is_empty() {
            s.task = self.office_ref(&a.office).map(|o| o.project.clone()).unwrap_or_default();
        }
        self.next_run += 1;
        let run = self.next_run;
        let cancel = Arc::new(AtomicBool::new(false));
        let messages: Vec<(bool, String)> = if s.chat {
            let mut h: Vec<&Msg> = a.chat.iter().rev().take(24).collect();
            h.reverse();
            while h.first().map(|m| !m.user).unwrap_or(false) {
                h.remove(0);
            }
            h.iter().map(|m| (m.user, m.text.clone())).collect()
        } else {
            vec![(true, Self::task_msg(&s.task, &s.from))]
        };
        let provider = Self::provider_of(&a);
        let anthropic = provider == "anthropic";
        let model = if a.model.trim().is_empty() && Self::claude_models(provider) { self.store.settings.model.trim().to_string() } else { a.model.trim().to_string() };
        // the command-line tools have a default model, so an empty one is fine there
        let ready = self.ready(provider) && (!model.is_empty() || Self::is_cli(provider));
        let pname = data::provider(provider).name;
        let demo = (!ready).then(|| {
            if s.chat {
                format!("(Demo reply) Hi, I'm {}. Set up {pname} in Settings and pick my model, and I'll answer for real.", a.name)
            } else {
                self.demo_text(&a, &s.task)
            }
        });
        let req = Req {
            run,
            provider: provider.to_string(),
            base: self.base_for(provider),
            key: self.key_for(provider),
            model,
            effort: if a.effort.trim().is_empty() { self.store.settings.effort.clone() } else { a.effort.clone() },
            system: self.system_for(&a, s.chat, export::pick(&a.fmt, &s.task), &s.task),
            workdir: self.folder_of(&a.office),
            messages,
            web: a.web && !s.chat && anthropic,
            cancel: cancel.clone(),
            demo,
            cli: self.clis.get(provider).cloned().flatten(),
            brain: self.brain.clone().filter(|_| self.uses_brain(&a)).map(|b| {
                let q = if s.chat { a.chat.iter().rev().find(|m| m.user).map(|m| m.text.clone()).unwrap_or_default() } else { s.task.clone() };
                let project = self.office_ref(&a.office).map(|o| o.project.clone()).unwrap_or_default();
                (b, format!("{q}\n{} {project}", a.role))
            }),
        };
        api::spawn(req, self.tx.clone(), ctx.clone());
        if !s.chat {
            if let Some(x) = self.agent_mut(id) {
                x.started = data::now_secs();
            }
        }
        let again = (!s.chat).then(|| s.clone());
        let rt = self.rt.entry(id.to_string()).or_default();
        *rt = Rt {
            start: again,
            phase: if s.chat { Phase::Thinking } else { Phase::Reading },
            t0: now,
            run,
            busy: true,
            chat: s.chat,
            cancel,
            from: s.from.map(|f| f.name),
            depth: s.depth,
            msg: s.msg,
            ..Default::default()
        };
    }

    /// What an office's toggle button does now.
    fn office_toggle(&self, office: &str) -> Toggle {
        if self.paused.contains_key(office) {
            return Toggle::Continue;
        }
        let ids: Vec<&str> = self.crew(office).iter().map(|a| a.id.as_str()).collect();
        let working = ids.iter().any(|id| self.rt.get(*id).map(|r| (r.busy && !r.chat) || r.pending.is_some()).unwrap_or(false))
            || self.flights.iter().any(|f| ids.contains(&f.to_id.as_str()));
        if working { Toggle::Pause } else { Toggle::Start }
    }

    /// Starts an office: its manager plans the project, or, with no manager, each agent that has
    /// a task and isn't waiting on a hand-off starts; the arrows carry the work on from there.
    fn start_office(&mut self, ctx: &egui::Context, office: &str, now: f64) -> Result<(), String> {
        let crew: Vec<Agent> = self.crew(office).into_iter().cloned().collect();
        if let Some(m) = crew.iter().find(|a| Self::is_manager(a)) {
            let project = self.office_ref(office).map(|o| o.project.trim().is_empty()).unwrap_or(true);
            if project && m.task.trim().is_empty() {
                return Err(format!("Write what {} is working on (the Project, in the panel on the right) first.", self.office_name(office)));
            }
            self.start(ctx, now, &m.id, Start { task: m.task.clone(), from: None, depth: 0, chat: false, msg: false });
            return Ok(());
        }
        let reach: Vec<Agent> = self.reach(office).into_iter().cloned().collect();
        let first: Vec<&Agent> = crew.iter().filter(|a| !a.task.trim().is_empty() && !reach.iter().any(|o| o.handoffs.contains(&a.id))).collect();
        if first.is_empty() {
            return Err("Give an agent in this room a task first.".into());
        }
        for a in first {
            self.start(ctx, now, &a.id, Start { task: a.task.clone(), from: None, depth: 0, chat: false, msg: false });
        }
        Ok(())
    }

    /// Pauses an office: running tasks stop and are kept, and anything queued waits.
    fn pause_office(&mut self, office: &str) {
        let mut held = vec![];
        for id in self.crew(office).iter().map(|a| a.id.clone()).collect::<Vec<_>>() {
            let Some(rt) = self.rt.get_mut(&id) else { continue };
            if rt.busy && !rt.chat {
                rt.cancel.store(true, Ordering::Relaxed);
                if let Some(s) = rt.start.take() {
                    held.push((id.clone(), s));
                }
                rt.busy = false;
                rt.run = 0;
                rt.phase = Phase::Idle;
                rt.text.clear();
            }
            if let Some(s) = rt.pending.take() {
                held.push((id.clone(), s));
            }
        }
        self.paused.insert(office.to_string(), held);
    }

    /// Continues a paused office where it left off.
    fn resume_office(&mut self, ctx: &egui::Context, office: &str, now: f64) {
        let Some(held) = self.paused.remove(office) else { return };
        for (id, s) in held {
            if self.rt.get(&id).map(|r| r.busy).unwrap_or(false) {
                self.rt.entry(id).or_default().pending = Some(s);
            } else {
                self.start(ctx, now, &id, s);
            }
        }
    }

    /// True while this agent's work is held by a paused office.
    fn held(&self, id: &str) -> bool {
        self.agent(id).and_then(|a| self.paused.get(&a.office)).map(|h| h.iter().any(|(i, _)| i == id)).unwrap_or(false)
    }

    fn stop(&mut self, id: &str, _now: f64) {
        if let Some(rt) = self.rt.get_mut(id) {
            rt.cancel.store(true, Ordering::Relaxed);
            rt.busy = false;
            rt.run = 0;
            rt.err = "Stopped.".into();
            rt.pending = None;
            rt.phase = Phase::Idle;
        }
    }

    fn tick(&mut self, ctx: &egui::Context, now: f64) {
        if let Some(rx) = &self.brain_rx {
            if let Ok((dir, r)) = rx.try_recv() {
                self.brain_rx = None;
                match r {
                    Ok(b) => {
                        self.brain_note = format!("Connected: {} notes.", b.notes.len());
                        self.brain = Some(Arc::new(b));
                        self.store.settings.brain_dir = dir;
                        self.dirty = true;
                    }
                    Err(e) => {
                        self.brain = None;
                        self.brain_note = e;
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Ev::Text { run, text } => {
                    if let Some(rt) = self.rt.values_mut().find(|r| r.run == run && r.busy) {
                        rt.text = text;
                    }
                }
                Ev::Done { run, result } => {
                    if let Some(rt) = self.rt.values_mut().find(|r| r.run == run && r.busy) {
                        rt.result = Some(result);
                    }
                }
                Ev::Models { provider, result } => {
                    let note = match result {
                        Ok(m) if m.is_empty() => "No chat models found.".to_string(),
                        Ok(m) => {
                            let n = m.len();
                            self.store.settings.models.insert(provider.clone(), m);
                            self.dirty = true;
                            format!("{n} model{} available", if n == 1 { "" } else { "s" })
                        }
                        Err(e) => e,
                    };
                    self.model_notes.insert(provider, note);
                }
            }
        }
        let ids: Vec<String> = self.store.agents.iter().map(|a| a.id.clone()).collect();
        let mut finish = vec![];
        for id in &ids {
            let Some(rt) = self.rt.get_mut(id) else { continue };
            let el = now - rt.t0;
            let go = |rt: &mut Rt, p: Phase| {
                rt.phase = p;
                rt.t0 = now;
            };
            match rt.phase {
                Phase::Reading if el > 1.2 => go(rt, Phase::Thinking),
                Phase::Thinking if rt.busy && !rt.text.is_empty() => go(rt, Phase::Typing),
                _ => {}
            }
            if rt.busy && rt.result.is_some() && matches!(rt.phase, Phase::Reading | Phase::Thinking | Phase::Typing) {
                finish.push(id.clone());
            }
        }
        for id in finish {
            self.finish(&id, now);
        }
        // flights land
        let mut landed = vec![];
        self.flights.retain(|f| {
            if now - f.t0 >= 1.5 {
                landed.push((f.to_id.clone(), f.payload.clone(), f.task.clone(), f.depth, f.msg));
                false
            } else {
                true
            }
        });
        for (to, payload, task, depth, msg) in landed {
            let task = task.unwrap_or_else(|| self.agent(&to).map(|a| a.task.clone()).unwrap_or_default());
            let busy = self.rt.get(&to).map(|r| r.busy).unwrap_or(false);
            let s = Start { task, from: Some(payload), depth, chat: false, msg };
            if busy {
                let rt = self.rt.entry(to).or_default();
                // work from several teammates that arrives while busy is read together
                match rt.pending.as_mut().and_then(|p| p.from.as_mut().map(|f| (f, &mut p.depth))) {
                    Some((f, d)) if !f.assign && !s.from.as_ref().map(|x| x.assign).unwrap_or(false) => {
                        let n = s.from.unwrap();
                        f.text = format!("{}\n\n--- From {} ({}) ---\n{}", f.text, n.name, n.role, n.text);
                        f.name = format!("{} and {}", f.name, n.name);
                        *d = (*d).max(s.depth);
                    }
                    _ => rt.pending = Some(s),
                }
            } else {
                self.start(ctx, now, &to, s);
            }
        }
        // queued starts
        let ready: Vec<String> = self
            .rt
            .iter()
            .filter(|(_, r)| r.pending.is_some() && !r.busy)
            .map(|(k, _)| k.clone())
            .collect();
        for id in ready {
            if let Some(s) = self.rt.get_mut(&id).and_then(|r| r.pending.take()) {
                self.start(ctx, now, &id, s);
            }
        }
    }

    fn finish(&mut self, id: &str, now: f64) {
        let Some(rt) = self.rt.get_mut(id) else { return };
        let Some(result) = rt.result.take() else { return };
        rt.busy = false;
        rt.t0 = now;
        let chat = rt.chat;
        let depth = rt.depth;
        let msg = rt.msg;
        let o = match result {
            Ok(o) => o,
            Err(e) => {
                rt.phase = Phase::Error;
                rt.err = e.clone();
                if msg && e != "Stopped." {
                    self.post_reply(id, format!("Couldn't finish: {e}"), true);
                }
                return;
            }
        };
        rt.phase = Phase::Done;
        rt.finished = true;
        rt.err.clear();
        let text = o.text.clone();
        let Some(a) = self.agent_mut(id) else { return };
        if chat {
            a.chat.push(Msg { user: false, text: o.text });
            self.dirty = true;
            return;
        }
        a.out = o.text;
        a.out_at = Some(data::now_secs());
        if msg {
            let mgr = Self::is_manager(a);
            let names: Vec<String> = self.store.agents.iter().map(|x| x.name.clone()).collect();
            // a manager's reply: the plan, without the HIRE and ASSIGN lines
            let reply = if mgr { data::parse_assignments(&data::parse_hires(&text).0, &names).0 } else { export::fold_files(&text) };
            self.post_reply(id, reply, false);
        }
        let Some(a) = self.agent_mut(id) else { return };
        a.sources = o.sources;
        a.demo = o.demo;
        let a = a.clone();
        let office_name = self.office_name(&a.office);
        let topic = if a.task.trim().is_empty() { self.office_ref(&a.office).map(|o| o.project.clone()).unwrap_or_default() } else { a.task.clone() };
        let fmt = export::pick(&a.fmt, &a.task);
        let mut changes: Vec<project::Change> = vec![];
        let files: Vec<String> = match self.folder_of(&a.office) {
            // demo text never goes into your project
            Some(_) if a.demo => vec![],
            Some(dir) => match project::apply(&dir, project::files_for(&topic, &a.name, &a.out, fmt, !Self::is_manager(&a)), a.started, &a.name) {
                Ok(c) => {
                    let v = c.iter().map(|c| dir.join(&c.rel).to_string_lossy().to_string()).collect();
                    changes = c;
                    v
                }
                Err(e) => {
                    self.out_note = format!("Couldn't save {}'s files: {e}", a.name);
                    vec![]
                }
            },
            None => match data::save_output(&a.name, &a.role, &office_name, &topic, &a.out, a.demo, fmt) {
                Ok(v) => v.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).collect(),
                Err(e) => {
                    self.out_note = format!("Couldn't save {}'s result: {e}", a.name);
                    vec![]
                }
            },
        };
        if let Some(x) = self.agent_mut(id) {
            x.out_files = files;
            x.changes = changes;
        }
        self.outputs_at = -100.0;
        self.dirty = true;
        if depth >= 5 || text.trim().is_empty() {
            return;
        }
        let col = scene::rgb(a.shirt);
        if Self::is_manager(&a) {
            let (text, hires) = data::parse_hires(&text);
            // requested name -> the name the new hire actually got (taken names are replaced)
            let mut alias: Vec<(String, String)> = vec![];
            if !a.no_hire {
                for (name, role) in hires.into_iter().take(3) {
                    if let Some((_, got)) = self.hire_for(&a, &name, &role, now) {
                        alias.push((name, got));
                    }
                }
            }
            let team: Vec<Agent> = self.reach(&a.office).into_iter().filter(|t| t.id != a.id && !Self::is_manager(t)).cloned().collect();
            let mut names: Vec<String> = team.iter().map(|t| t.name.clone()).collect();
            names.extend(alias.iter().filter(|(asked, got)| asked != got).map(|(asked, _)| asked.clone()));
            let (plan, assigned) = data::parse_assignments(&text, &names);
            let assigned: Vec<(String, String)> = assigned
                .into_iter()
                .map(|(n, w)| (alias.iter().find(|(asked, got)| asked != got && asked.eq_ignore_ascii_case(&n)).map(|x| x.1.clone()).unwrap_or(n), w))
                .collect();
            if !assigned.is_empty() {
                let payload = From { name: a.name.clone(), role: a.role.clone(), text: plan, assign: true };
                let mut n = 0.0;
                for (name, work) in assigned {
                    let Some(t) = team.iter().find(|t| t.name == name) else { continue };
                    // someone fed by a teammate's hand-off waits for that work, with these instructions
                    let fed = team.iter().any(|o| o.handoffs.contains(&t.id));
                    if let Some(x) = self.agent_mut(&t.id) {
                        x.task = work.clone();
                    }
                    if !fed {
                        self.flights.push(Flight {
                            from_id: a.id.clone(),
                            to_id: t.id.clone(),
                            t0: now + 0.6 + n * 0.35,
                            col,
                            payload: payload.clone(),
                            task: Some(work),
                            depth: depth + 1,
                            msg,
                        });
                        n += 1.0;
                    }
                }
                return;
            }
        }
        let reach: Vec<String> = self.reach(&a.office).iter().map(|x| x.id.clone()).collect();
        for to in a.handoffs.iter().filter(|h| *h != id && reach.contains(h)) {
            let payload = From { name: a.name.clone(), role: a.role.clone(), text: text.clone(), assign: false };
            self.flights.push(Flight { from_id: a.id.clone(), to_id: to.clone(), t0: now + 0.3, col, payload, task: None, depth: depth + 1, msg });
        }
    }

    // ---------- message bar ----------

    fn post_reply(&mut self, id: &str, text: String, err: bool) {
        let Some(a) = self.agent(id) else { return };
        let post = data::Post { at: data::now_secs(), user: false, agent: a.id.clone(), from: a.name.clone(), to: self.office_name(&a.office), text, err };
        self.push_post(post);
    }

    fn push_post(&mut self, p: data::Post) {
        self.store.messages.push(p);
        let n = self.store.messages.len();
        if n > 300 {
            self.store.messages.drain(..n - 300);
            self.msg_seen = self.msg_seen.saturating_sub(n - 300);
        }
        self.dirty = true;
    }

    fn msg_label(&self, to: &MsgTo) -> String {
        match to {
            MsgTo::All => "All offices".into(),
            MsgTo::Office(o) => self.office_name(o),
            MsgTo::Agent(a) => self.agent(a).map(|a| format!("{} ({})", a.name, self.office_name(&a.office))).unwrap_or_else(|| "Nobody".into()),
        }
    }

    /// Sends a task from the message bar. An office with a manager gets it through the manager,
    /// who plans and hands out the work; in an office without one, every agent gets it.
    fn send_message(&mut self, ctx: &egui::Context, now: f64) {
        let text = self.msg_text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let to = self.msg_to.clone();
        let offices: Vec<String> = match &to {
            MsgTo::All => self.store.offices.iter().map(|o| o.id.clone()).collect(),
            MsgTo::Office(o) => vec![o.clone()],
            MsgTo::Agent(_) => vec![],
        };
        let mut starts: Vec<(String, String)> = vec![];
        let mut via: Vec<String> = vec![];
        let mut empty: Vec<String> = vec![];
        if let MsgTo::Agent(id) = &to {
            if let Some(a) = self.agent(id) {
                starts.push((a.id.clone(), text.clone()));
            }
        }
        for o in &offices {
            let crew: Vec<Agent> = self.crew(o).into_iter().cloned().collect();
            if crew.is_empty() {
                empty.push(self.office_name(o));
                continue;
            }
            match crew.iter().find(|a| Self::is_manager(a)) {
                Some(m) => {
                    starts.push((m.id.clone(), text.clone()));
                    via.push(format!("{} via {}", self.office_name(o), m.name));
                }
                None => {
                    for a in &crew {
                        let part = format!("{text}\n\n(This message went to everyone in {}. Do the part that fits your role as {}.)", self.office_name(o), a.role);
                        starts.push((a.id.clone(), part));
                    }
                    via.push(format!("{} ({} agents)", self.office_name(o), crew.len()));
                }
            }
        }
        let mut label = self.msg_label(&to);
        match to {
            MsgTo::Office(_) if !via.is_empty() => label = via.join(", "),
            MsgTo::All if !via.is_empty() => label = format!("{label}: {}", via.join(", ")),
            _ => {}
        }
        self.push_post(data::Post { at: data::now_secs(), user: true, agent: String::new(), from: "You".into(), to: label, text: text.clone(), err: false });
        if !empty.is_empty() {
            let note = format!("{} {} no agents yet, so nobody there got it.", empty.join(", "), if empty.len() == 1 { "has" } else { "have" });
            self.push_post(data::Post { at: data::now_secs(), from: "Agent Studio".into(), text: note, err: true, ..Default::default() });
        }
        for (id, task) in starts {
            if let Some(a) = self.agent_mut(&id) {
                a.task = text.clone();
            }
            let s = Start { task, from: None, depth: 0, chat: false, msg: true };
            if self.rt.get(&id).map(|r| r.busy).unwrap_or(false) {
                // busy agents pick it up when they finish
                self.rt.entry(id).or_default().pending = Some(s);
            } else {
                self.start(ctx, now, &id, s);
            }
        }
        self.msg_text.clear();
        self.msg_open = true;
        self.dirty = true;
    }

    fn set_msg_collapsed(&mut self, c: bool) {
        self.store.settings.msg_collapsed = c;
        self.dirty = true;
    }

    fn message_bar(&mut self, ui: &mut egui::Ui, now: f64) {
        let n = self.store.messages.len();
        if self.store.settings.msg_collapsed {
            // folded: a slim strip; click anywhere on it to open the bar
            let unread = n.saturating_sub(self.msg_seen);
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
            let p = ui.painter();
            chat_icon(p, pos2(rect.left() + 10.0, rect.center().y + 1.0), 17.0, primary(), surface());
            let g = p.layout_no_wrap("Messages".into(), scene::semi(14.0), ink());
            let gw = g.size().x;
            p.galley(pos2(rect.left() + 26.0, rect.center().y - g.size().y / 2.0), g, ink());
            let note = if unread > 0 { format!("{unread} new repl{}", if unread == 1 { "y" } else { "ies" }) } else { "Send a task to one office or all of them".into() };
            p.text(pos2(rect.left() + 38.0 + gw, rect.center().y), Align2::LEFT_CENTER, note, scene::semi(12.5), if unread > 0 { scene::CORAL } else { muted() });
            chevron(p, pos2(rect.right() - 12.0, rect.center().y), true, if resp.hovered() { primary() } else { muted() });
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.on_hover_text("Open the message bar").clicked() {
                self.set_msg_collapsed(false);
                self.msg_focus = true;
            }
            return;
        }
        if self.msg_open {
            self.msg_seen = n;
            let mut jump: Option<(String, String)> = None;
            ScrollArea::vertical().max_height(190.0).auto_shrink([false, true]).stick_to_bottom(true).show(ui, |ui| {
                if n == 0 {
                    ui.label(RichText::new("No messages yet. Send a task to one office or all of them, and each office's manager (or everyone, if there's no manager) gets to work. Replies show up here.").color(muted()));
                }
                for p in self.store.messages.iter().rev().take(60).rev() {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let col = if p.user {
                            primary()
                        } else if p.err {
                            RED
                        } else {
                            self.agent(&p.agent).map(|a| deep(scene::rgb(a.shirt), 0.15)).unwrap_or(muted())
                        };
                        ui.label(RichText::new(data::ago(p.at)).small().color(muted()));
                        ui.label(RichText::new(&p.from).font(scene::semi(13.0)).color(col));
                        if !p.to.is_empty() {
                            ui.label(RichText::new(if p.user { format!("→ {}", p.to) } else { format!("· {}", p.to) }).small().color(muted()));
                        }
                        let one: String = p.text.split_whitespace().collect::<Vec<_>>().join(" ");
                        let short: String = one.chars().take(260).collect();
                        let more = one.chars().count() > 260;
                        ui.label(RichText::new(format!("{short}{}", if more { "..." } else { "" })).color(if p.err { RED } else { ink() }));
                        if !p.agent.is_empty() {
                            if let Some(a) = self.agent(&p.agent) {
                                if ui.link(RichText::new("Open").small()).on_hover_text(format!("See {}'s full result", a.name)).clicked() {
                                    jump = Some((a.office.clone(), a.id.clone()));
                                }
                            }
                        }
                    });
                }
            });
            if let Some((o, a)) = jump {
                self.office = o;
                self.side_tab = Side::Team;
                self.select(Some(a));
            }
            ui.add_space(4.0);
        }
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            chat_icon(ui.painter(), ir.center(), 19.0, primary(), surface());
            ui.label(RichText::new("Message").font(scene::semi(14.0)).color(ink()));
            // keep the target valid when offices or agents go away
            let valid = match &self.msg_to {
                MsgTo::All => true,
                MsgTo::Office(o) => self.store.offices.iter().any(|x| &x.id == o),
                MsgTo::Agent(a) => self.agent(a).is_some(),
            };
            if !valid {
                self.msg_to = MsgTo::All;
            }
            let mut to = self.msg_to.clone();
            egui::ComboBox::from_id_salt("msgto").width(190.0).selected_text(self.msg_label(&to)).height(360.0).show_ui(ui, |ui| {
                let all = self.store.agents.len();
                ui.selectable_value(&mut to, MsgTo::All, format!("All offices · {all} agent{}", if all == 1 { "" } else { "s" }));
                ui.separator();
                for o in &self.store.offices {
                    let crew = self.crew(&o.id);
                    let lead = crew.iter().find(|a| Self::is_manager(a)).map(|m| format!(" · via {}", m.name)).unwrap_or_else(|| format!(" · {} agent{}", crew.len(), if crew.len() == 1 { "" } else { "s" }));
                    ui.selectable_value(&mut to, MsgTo::Office(o.id.clone()), format!("{}{lead}", o.name));
                }
                if !self.store.agents.is_empty() {
                    ui.separator();
                    for a in &self.store.agents {
                        ui.selectable_value(&mut to, MsgTo::Agent(a.id.clone()), format!("{} · {}, {}", a.name, a.role, self.office_name(&a.office)));
                    }
                }
            });
            self.msg_to = to;
            let unread = n.saturating_sub(self.msg_seen);
            let hist = if self.msg_open { "Hide history".to_string() } else if unread > 0 { format!("History ({unread} new)") } else { "History".to_string() };
            let right = if self.msg_open && n > 0 { 290.0 } else { 196.0 };
            let hint = match &self.msg_to {
                MsgTo::All => "Send a task to every office".to_string(),
                MsgTo::Office(_) => format!("Send a task to {}", self.msg_label(&self.msg_to)),
                MsgTo::Agent(a) => format!("Send a task to {}", self.agent(a).map(|a| a.name.clone()).unwrap_or_default()),
            };
            let r = ui.add(TextEdit::singleline(&mut self.msg_text).desired_width((ui.available_width() - right).max(160.0)).hint_text(hint));
            if self.msg_focus {
                r.request_focus();
                self.msg_focus = false;
            }
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let send = ui.add_enabled(!self.msg_text.trim().is_empty(), primary_btn("Send")).clicked();
            if enter || send {
                let ctx = ui.ctx().clone();
                self.send_message(&ctx, now);
                r.request_focus();
            }
            if ui.button(hist).clicked() {
                self.msg_open = !self.msg_open;
            }
            if self.msg_open && n > 0 && ui.button("Clear").on_hover_text("Clear the message history").clicked() {
                self.store.messages.clear();
                self.msg_seen = 0;
                self.dirty = true;
            }
            let (cr, cresp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
            if cresp.hovered() {
                ui.painter().rect_filled(cr, 6.0, tint(primary(), 0.88));
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            chevron(ui.painter(), cr.center(), false, if cresp.hovered() { primary() } else { muted() });
            if cresp.on_hover_text("Fold the message bar away").clicked() {
                self.set_msg_collapsed(true);
            }
        });
    }

    // ---------- canvas ----------

    /// Where every node and room frame sits, in canvas units. Agents you haven't moved are laid
    /// out left to right in the order work flows: managers first, then each hand-off one column on.
    fn places(&self) -> Places {
        let mut nodes = HashMap::new();
        let mut frames = vec![];
        let mut y = 0.0f32;
        for o in &self.store.offices {
            let crew = self.crew(&o.id);
            let mut col: HashMap<&str, usize> = HashMap::new();
            let boss = crew.iter().any(|a| Self::is_manager(a));
            for a in &crew {
                col.insert(&a.id, if Self::is_manager(a) || !boss { 0 } else { 1 });
            }
            // push each agent one column past whoever hands work to it (bounded, so loops stop)
            for _ in 0..crew.len() {
                let mut moved = false;
                for a in &crew {
                    let c = col[a.id.as_str()];
                    for h in &a.handoffs {
                        if let Some(t) = col.get(h.as_str()).copied() {
                            if t <= c && c + 1 < 8 {
                                col.insert(h.as_str(), c + 1);
                                moved = true;
                            }
                        }
                    }
                }
                if !moved {
                    break;
                }
            }
            let origin = o.pos.map(|p| pos2(p[0], p[1])).unwrap_or(pos2(0.0, y));
            let mut rows: HashMap<usize, usize> = HashMap::new();
            let mut sorted = crew.clone();
            sorted.sort_by_key(|a| a.slot);
            let mut r = egui::Rect::NOTHING;
            for a in sorted {
                let c = col[a.id.as_str()];
                let row = rows.entry(c).or_insert(0);
                let at = match a.pos {
                    Some(p) => pos2(p[0], p[1]),
                    None => origin + vec2(24.0 + c as f32 * (NODE.x + 60.0), 60.0 + *row as f32 * (NODE.y + 22.0)),
                };
                *row += 1;
                nodes.insert(a.id.clone(), at);
                r = r.union(egui::Rect::from_min_size(at, NODE));
            }
            let frame = if crew.is_empty() {
                egui::Rect::from_min_size(origin, vec2(NODE.x * 2.0 + 108.0, 170.0))
            } else {
                let f = egui::Rect::from_min_max(r.min - vec2(24.0, 60.0), r.max + vec2(24.0, 24.0));
                // room for the name and the buttons in the header
                egui::Rect::from_min_max(f.min, pos2(f.max.x.max(f.min.x + 420.0), f.max.y))
            };
            y = y.max(frame.bottom() + 60.0);
            frames.push((o.id.clone(), frame));
        }
        Places { nodes, frames }
    }

    /// Top-left of an agent's node, in canvas units.
    fn node_pos(&self, a: &Agent) -> Pos2 {
        self.places().nodes.get(&a.id).copied().unwrap_or(Pos2::ZERO)
    }

    /// How far along the agent's current run is, and the mood its icon shows.
    fn progress(&self, id: &str, now: f64) -> (f32, scene::Mood) {
        use scene::Mood;
        if self.held(id) {
            return (0.0, Mood::Waiting);
        }
        let Some(r) = self.rt.get(id) else { return (0.0, Mood::Idle) };
        let el = (now - r.t0).max(0.0) as f32;
        if r.busy {
            let k = match r.phase {
                Phase::Reading => 0.04 + 0.1 * (el / 1.2).min(1.0),
                Phase::Thinking => 0.14 + 0.36 * (1.0 - (-el / 10.0).exp()),
                _ => 0.5 + 0.46 * (1.0 - (-(r.text.len() as f32) / 2500.0).exp()),
            };
            return (k, Mood::Busy);
        }
        if r.pending.is_some() {
            return (0.0, Mood::Waiting);
        }
        if r.phase == Phase::Error && r.err != "Stopped." {
            return (1.0, Mood::Error);
        }
        if r.finished {
            return (1.0, Mood::Done);
        }
        (0.0, Mood::Idle)
    }

    /// One line on what the agent is doing.
    fn doing(&self, a: &Agent, now: f64) -> String {
        let r = self.rt.get(&a.id);
        if r.map(|r| now < r.hello).unwrap_or(false) {
            return format!("Just joined as {}", a.role.to_lowercase());
        }
        let busy = r.map(|r| r.busy).unwrap_or(false);
        let chat = r.map(|r| r.chat).unwrap_or(false);
        let (label, _) = self.status(&a.id);
        let what = if chat {
            a.chat.iter().rev().find(|m| m.user).map(|m| m.text.clone()).unwrap_or_default()
        } else if busy || self.held(&a.id) || r.map(|r| r.pending.is_some() || r.finished).unwrap_or(false) {
            // a manager with no task of its own plans the office project
            if Self::is_manager(a) && a.task.trim().is_empty() { self.office_ref(&a.office).map(|o| o.project.clone()).unwrap_or_default() } else { a.task.clone() }
        } else {
            String::new()
        };
        let what: String = what.split_whitespace().collect::<Vec<_>>().join(" ");
        let from = r.and_then(|r| r.from.clone()).filter(|_| busy && !chat);
        match (what.is_empty(), from) {
            (_, Some(f)) if what.is_empty() => format!("{label} · work from {f}"),
            (true, _) if label == "Idle" && Self::is_manager(a) => "Idle · plans for the whole team".into(),
            (true, _) if label == "Idle" => "Idle · ready for a task".into(),
            (true, _) => label,
            (false, _) => format!("{label} · {what}"),
        }
    }

    fn canvas_ui(&mut self, ui: &mut egui::Ui, now: f64) {
        let (rect, bg) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let p = ui.painter_at(rect);
        let z = self.zoom;
        let org = rect.min + self.pan;
        let to_s = |c: Pos2| org + c.to_vec2() * z;
        let from_s = |s: Pos2| ((s - org) / z).to_pos2();
        let pointer = ui.ctx().pointer_hover_pos().filter(|q| rect.contains(*q));
        let dark = DARK_ON.load(Ordering::Relaxed);

        // dotted grid
        let step = 28.0 * z;
        if step > 8.0 {
            let dot = if dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(22) };
            let x0 = rect.left() + (org.x - rect.left()).rem_euclid(step);
            let y0 = rect.top() + (org.y - rect.top()).rem_euclid(step);
            let mut y = y0;
            while y < rect.bottom() {
                let mut x = x0;
                while x < rect.right() {
                    p.circle_filled(pos2(x, y), 1.1, dot);
                    x += step;
                }
                y += step;
            }
        }

        // background: drag pans, scroll zooms, click clears the selection
        if bg.dragged() && matches!(self.drag, None | Some(CDrag::Pan)) {
            self.drag = Some(CDrag::Pan);
            self.pan += bg.drag_delta();
            self.canvas_auto = false;
        }
        if let Some(q) = pointer {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let nz = (z * (1.0 + scroll * 0.0015)).clamp(0.4, 1.8);
                // keep the point under the mouse still
                let c = from_s(q);
                self.pan = q - rect.min - c.to_vec2() * nz;
                self.zoom = nz;
                self.canvas_auto = false;
            }
        }
        if bg.clicked() {
            self.select(None);
        }

        let offices: Vec<(String, String, Color32)> = self.store.offices.iter().map(|o| (o.id.clone(), o.name.clone(), self.accent(&o.id))).collect();
        let pl = self.places();
        let frames = pl.frames.clone();
        let frame_of = |id: &str| frames.iter().find(|f| f.0 == id).map(|f| f.1).unwrap_or(egui::Rect::NOTHING);
        let head_h = 44.0;

        // room links: dashed lines between frame headers
        let mut drawn = vec![];
        for o in &self.store.offices {
            for l in &o.links {
                let key = if o.id < *l { (o.id.clone(), l.clone()) } else { (l.clone(), o.id.clone()) };
                if drawn.contains(&key) {
                    continue;
                }
                drawn.push(key);
                let (a, b) = (frame_of(&o.id), frame_of(l));
                if a == egui::Rect::NOTHING || b == egui::Rect::NOTHING {
                    continue;
                }
                let pts: Vec<Pos2> = room_route(a, b).into_iter().map(to_s).collect();
                let col = if dark { Color32::from_rgb(140, 130, 190) } else { Color32::from_rgb(150, 140, 200) };
                p.extend(Shape::dashed_line(&rounded(&pts, 10.0 * z), Stroke::new(2.5 * z, col), 10.0 * z, 7.0 * z));
            }
        }

        // room frames
        let mut frame_hover: Option<String> = None;
        let mut actions: Vec<CAct> = vec![];
        let mut room_ports: Vec<(String, Pos2, Color32)> = vec![];
        for (id, name, accent) in &offices {
            let fr = frame_of(id);
            let sr = egui::Rect::from_min_max(to_s(fr.min), to_s(fr.max));
            let cur = *id == self.office;
            let fill = if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 6) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 150) };
            p.rect_filled(sr, 16.0 * z, fill);
            p.rect_stroke(sr, 16.0 * z, Stroke::new(if cur { 2.0 } else { 1.0 }, if cur { *accent } else { line() }), StrokeKind::Inside);
            if pointer.map(|q| sr.contains(q)).unwrap_or(false) {
                frame_hover = Some(id.clone());
            }
            // header: dot, name, how many are working, + hire
            let hr = egui::Rect::from_min_size(sr.min, vec2(sr.width(), head_h * z));
            p.circle_filled(hr.left_center() + vec2(20.0 * z, 0.0), 5.0 * z, *accent);
            let working = self.working_in(id);
            let n = self.crew(id).len();
            p.text(hr.left_center() + vec2(32.0 * z, 0.0), Align2::LEFT_CENTER, name, scene::bold(16.0 * z), ink());
            let w = ui.painter().layout_no_wrap(name.clone(), scene::bold(16.0 * z), ink()).size().x;
            let sub = if self.paused.contains_key(id) {
                "Paused".to_string()
            } else if working > 0 {
                format!("{working} of {n} working")
            } else {
                format!("{n} agent{}", if n == 1 { "" } else { "s" })
            };
            p.text(hr.left_center() + vec2(42.0 * z + w, 1.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.5 * z), muted());
            // the header drags the whole room; click makes it the current office
            // start / pause / continue
            let tog = self.office_toggle(id);
            let pill = egui::Rect::from_min_size(pos2(hr.right() - 62.0 * z - 96.0 * z, hr.center().y - 13.0 * z), vec2(96.0 * z, 26.0 * z));
            let tresp = ui.interact(pill, Id::unique(("toggle", id)), Sense::click());
            let (label, fill, fgc) = match tog {
                Toggle::Start => ("Start", primary(), Color32::WHITE),
                Toggle::Continue => ("Continue", primary(), Color32::WHITE),
                Toggle::Pause => ("Pause", AMBER.gamma_multiply(if dark { 0.35 } else { 0.18 }), fg(AMBER)),
            };
            let fill = if tresp.hovered() { if tog == Toggle::Pause { AMBER.gamma_multiply(0.4) } else { deep(fill, 0.85) } } else { fill };
            p.rect_filled(pill, 13.0 * z, fill);
            let gx = pill.left() + 16.0 * z;
            let cy = pill.center().y;
            if tog == Toggle::Pause {
                for dx in [-3.5, 2.0] {
                    p.rect_filled(egui::Rect::from_min_size(pos2(gx + dx * z, cy - 5.5 * z), vec2(3.0 * z, 11.0 * z)), 1.0, fgc);
                }
            } else {
                p.add(Shape::convex_polygon(vec![pos2(gx - 4.0 * z, cy - 6.0 * z), pos2(gx + 6.0 * z, cy), pos2(gx - 4.0 * z, cy + 6.0 * z)], fgc, Stroke::NONE));
            }
            p.text(pos2(gx + 12.0 * z, cy), Align2::LEFT_CENTER, label, scene::semi(13.0 * z), fgc);
            if tresp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if tresp
                .on_hover_text(match tog {
                    Toggle::Start => "Start this room: its manager plans the project, or each agent with a task starts",
                    Toggle::Pause => "Pause this room: running tasks stop and pick up again when you continue",
                    Toggle::Continue => "Continue where this room left off",
                })
                .clicked()
            {
                actions.push(CAct::Toggle(id.clone(), tog));
            }
            let hresp = ui.interact(egui::Rect::from_min_max(hr.min + vec2(14.0 * z, 0.0), pos2(pill.left() - 6.0 * z, hr.bottom())), Id::unique(("room", id)), Sense::click_and_drag());
            if hresp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            if hresp.clicked() {
                actions.push(CAct::Office(id.clone()));
            }
            if hresp.dragged() {
                self.drag = Some(CDrag::Room(id.clone()));
                actions.push(CAct::MoveRoom(id.clone(), hresp.drag_delta() / z));
            }
            // + hire button
            let plus = egui::Rect::from_center_size(hr.right_center() - vec2(44.0 * z, 0.0), vec2(24.0 * z, 24.0 * z));
            let presp = ui.interact(plus, Id::unique(("hire", id)), Sense::click());
            let full = n >= 8;
            p.circle_filled(plus.center(), 12.0 * z, primary().gamma_multiply(if presp.hovered() && !full { 0.3 } else { 0.14 }));
            p.text(plus.center(), Align2::CENTER_CENTER, "+", scene::bold(17.0 * z), if full { muted() } else { primary() });
            if presp.clicked() && !full {
                actions.push(CAct::Hire(id.clone()));
            }
            presp.on_hover_text(if full { "This room is full (8 agents)" } else { "Hire an agent into this room" });
            room_ports.push((id.clone(), hr.right_center() - vec2(16.0 * z, 0.0), *accent));
            if n == 0 {
                p.text(sr.center() + vec2(0.0, 14.0 * z), Align2::CENTER_CENTER, "No agents yet. Press + to hire one.", FontId::proportional(13.5 * z), muted());
            }
        }

        // hand-off arrows
        let agents: Vec<Agent> = self.store.agents.clone();
        let places = pl.nodes.clone();
        let pos_of = |id: &str| places.get(id).copied();
        let out_port = |n: Pos2| n + vec2(NODE.x, NODE.y / 2.0);
        let in_port = |n: Pos2| n + vec2(0.0, NODE.y / 2.0);
        // a path of right-angle turns from one node's out dot to another node's in dot (or a point)
        let path = |from: Pos2, to: Pos2, to_rect: egui::Rect| -> Vec<Pos2> {
            let pts = route(out_port(from), to, egui::Rect::from_min_size(from, NODE), to_rect);
            rounded(&pts.into_iter().map(to_s).collect::<Vec<_>>(), 9.0 * z)
        };
        let node_path = |a: Pos2, b: Pos2| path(a, in_port(b), egui::Rect::from_min_size(b, NODE));
        let mut hovered_edge: Option<(String, String, Pos2)> = None;
        for a in &agents {
            let Some(pa) = pos_of(&a.id) else { continue };
            for h in &a.handoffs {
                let Some(pb) = pos_of(h) else { continue };
                let pts = node_path(pa, pb);
                let near = pointer.map(|q| near_path(&pts, q, 6.0)).unwrap_or(false) && self.drag.is_none();
                let busy = self.rt.get(&a.id).map(|r| r.busy).unwrap_or(false);
                let col = if near { RED } else if busy { GOLD } else if dark { Color32::from_rgb(130, 120, 170) } else { Color32::from_rgb(160, 150, 200) };
                p.add(Shape::line(pts.clone(), Stroke::new(2.2 * z.max(0.7), col)));
                // arrowhead
                let tip = *pts.last().unwrap();
                let back = tip - vec2(9.0 * z, 0.0);
                p.add(Shape::convex_polygon(vec![tip, back + vec2(0.0, -5.0 * z), back + vec2(0.0, 5.0 * z)], col, Stroke::NONE));
                if near {
                    hovered_edge = Some((a.id.clone(), h.clone(), along(&pts, 0.5)));
                }
            }
        }
        if let Some((from, to, mid)) = &hovered_edge {
            let r = egui::Rect::from_center_size(*mid, vec2(20.0, 20.0));
            p.circle_filled(*mid, 10.0, RED);
            p.text(*mid, Align2::CENTER_CENTER, "×", scene::bold(15.0), Color32::WHITE);
            let resp = ui.interact(r.expand(4.0), Id::unique(("cut", from, to)), Sense::click()).on_hover_text("Remove this hand-off");
            if resp.clicked() || (bg.clicked() && pointer.map(|q| q.distance(*mid) < 14.0).unwrap_or(false)) {
                actions.push(CAct::Cut(from.clone(), to.clone()));
            }
        }

        // work on its way: a dot along the path
        for f in &self.flights {
            if now < f.t0 {
                continue;
            }
            let (Some(pa), Some(pb)) = (pos_of(&f.from_id), pos_of(&f.to_id)) else { continue };
            let pts = node_path(pa, pb);
            let k = ((now - f.t0) / 1.5).clamp(0.0, 1.0) as f32;
            let k = k * k * (3.0 - 2.0 * k);
            if f.payload.assign {
                // a manager's plan has no arrow: show its path faintly
                p.add(Shape::line(pts.clone(), Stroke::new(1.5, f.col.gamma_multiply(0.35))));
            }
            let c = along(&pts, k);
            p.circle_filled(c, 9.0 * z, f.col.gamma_multiply(0.25));
            p.circle_filled(c, 5.5 * z, f.col);
        }

        // agent nodes
        for a in &agents {
            let np = places[&a.id];
            let sr = egui::Rect::from_min_size(to_s(np), NODE * z);
            if !sr.intersects(rect) {
                continue;
            }
            // the node's own area stops short of its connection dots, so those always win the drag
            let hit = egui::Rect::from_min_max(sr.min + vec2(9.0 * z, 0.0), sr.max - vec2(11.0 * z, 0.0));
            let resp = ui.interact(hit, Id::unique(("node", &a.id)), Sense::click_and_drag());
            let sel = self.sel.as_deref() == Some(a.id.as_str());
            let manager = Self::is_manager(a);
            let (k, mood) = self.progress(&a.id, now);
            let (_, scol) = self.status(&a.id);
            let skill_drop = resp.dnd_hover_payload::<SkillDrag>().is_some();
            let wire_target = matches!(&self.drag, Some(CDrag::Wire(f)) if *f != a.id) && resp.contains_pointer() && !manager;
            // card
            p.rect_filled(sr.translate(vec2(0.0, 2.0 * z)), 14.0 * z, Color32::from_black_alpha(if dark { 60 } else { 14 }));
            p.rect_filled(sr, 14.0 * z, card_bg());
            let border = if skill_drop || wire_target {
                Stroke::new(2.5, GOLD)
            } else if sel {
                Stroke::new(2.0, primary())
            } else if resp.hovered() {
                Stroke::new(1.5, deep(line(), 0.8))
            } else {
                Stroke::new(1.0, line())
            };
            p.rect_stroke(sr, 14.0 * z, border, StrokeKind::Inside);
            // icon
            let ic = sr.left_top() + vec2(36.0 * z, NODE.y * z / 2.0 + 4.0 * z);
            let seed = a.id.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) as f32 / u32::MAX as f32;
            scene::icon(&p, ic, 20.0 * z, look(a), scene::rgb(a.shirt), mood, now, seed);
            // text
            let tx = sr.left() + 76.0 * z;
            let tw = sr.right() - tx - 14.0 * z;
            let font = scene::semi(14.5 * z);
            p.text(pos2(tx, sr.top() + 12.0 * z), Align2::LEFT_TOP, &a.name, font.clone(), ink());
            let nw = ui.painter().layout_no_wrap(a.name.clone(), font, ink()).size().x;
            let role: String = a.role.chars().take(22).collect();
            p.text(pos2(tx + nw + 7.0 * z, sr.top() + 14.0 * z), Align2::LEFT_TOP, role, FontId::proportional(12.0 * z), muted());
            let doing = self.doing(a, now);
            let g = ui.painter().layout(doing, FontId::proportional(12.0 * z), fg(scol), f32::INFINITY);
            let g = if g.size().x > tw {
                let mut t = g.text().to_string();
                while !t.is_empty() && ui.painter().layout_no_wrap(format!("{t}…"), FontId::proportional(12.0 * z), scol).size().x > tw {
                    t.pop();
                }
                ui.painter().layout_no_wrap(format!("{}…", t.trim_end()), FontId::proportional(12.0 * z), fg(scol))
            } else {
                g
            };
            p.galley(pos2(tx, sr.top() + 34.0 * z), g, fg(scol));
            // progress bar
            let bar = egui::Rect::from_min_size(pos2(tx, sr.bottom() - 17.0 * z), vec2(tw, 5.0 * z));
            p.rect_filled(bar, 3.0 * z, if dark { Color32::from_white_alpha(20) } else { Color32::from_black_alpha(16) });
            if k > 0.0 {
                let col = match mood {
                    scene::Mood::Done => GREEN,
                    scene::Mood::Error => RED,
                    _ => GOLD,
                };
                let fill = egui::Rect::from_min_size(bar.min, vec2(bar.width() * k, bar.height()));
                p.rect_filled(fill, 3.0 * z, col);
                if mood == scene::Mood::Busy {
                    // a sheen running along the filled part
                    let x = fill.left() + ((now * 0.9).fract() as f32) * (fill.width() + 30.0) - 15.0;
                    let s = egui::Rect::from_min_max(pos2((x - 12.0).max(fill.left()), fill.top()), pos2((x + 12.0).min(fill.right()), fill.bottom()));
                    if s.width() > 0.0 {
                        p.rect_filled(s, 3.0 * z, Color32::from_white_alpha(90));
                    }
                }
            }
            // ports: in on the left, out on the right (managers plan instead of passing work on)
            if !manager {
                let ip = to_s(in_port(np));
                p.circle_filled(ip, 5.0 * z, surface());
                p.circle_stroke(ip, 5.0 * z, Stroke::new(1.5, line()));
                let op = to_s(out_port(np));
                let orr = egui::Rect::from_center_size(op, vec2(18.0 * z, 18.0 * z));
                let oresp = ui.interact(orr, Id::unique(("oport", &a.id)), Sense::click_and_drag());
                let hot = oresp.hovered() || matches!(&self.drag, Some(CDrag::Wire(f)) if *f == a.id);
                p.circle_filled(op, 6.0 * z, if hot { primary() } else { surface() });
                p.circle_stroke(op, 6.0 * z, Stroke::new(2.0, primary()));
                if oresp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                }
                if oresp.drag_started() {
                    self.drag = Some(CDrag::Wire(a.id.clone()));
                }
                oresp.on_hover_text("Drag to another agent to pass this agent's work on");
            }
            // skills dropped on the node
            if let Some(payload) = resp.dnd_release_payload::<SkillDrag>() {
                actions.push(CAct::Skill(a.id.clone(), payload.0.clone()));
            }
            if resp.hovered() && self.drag.is_none() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                actions.push(CAct::Select(a.id.clone()));
            }
            if resp.dragged() && matches!(self.drag, None | Some(CDrag::Node(_))) {
                self.drag = Some(CDrag::Node(a.id.clone()));
                actions.push(CAct::MoveNode(a.id.clone(), resp.drag_delta() / z));
            }
        }

        // room ports, on top of everything: drag one to another room to connect them
        for (id, port, accent) in &room_ports {
            let (port, accent) = (*port, *accent);
            // room port: drag to another room to connect them
            let prr = egui::Rect::from_center_size(port, vec2(20.0 * z, 20.0 * z));
            let prsp = ui.interact(prr, Id::unique(("rport", id)), Sense::click_and_drag());
            p.circle_filled(port, 6.5 * z, surface());
            p.circle_stroke(port, 6.5 * z, Stroke::new(2.0, accent));
            if prsp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                p.circle_filled(port, 3.0 * z, accent);
            }
            if prsp.drag_started() {
                self.drag = Some(CDrag::RoomWire(id.clone()));
            }
            prsp.on_hover_text("Drag to another room to connect them");
        }

        // the wire being drawn
        let released = ui.input(|i| i.pointer.any_released());
        let latest = ui.ctx().pointer_latest_pos();
        match self.drag.clone() {
            Some(CDrag::Wire(from)) => {
                if let (Some(pa), Some(q)) = (pos_of(&from), latest) {
                    let end = from_s(q);
                    let pts = path(pa, end, egui::Rect::from_center_size(end, Vec2::ZERO));
                    p.add(Shape::line(pts, Stroke::new(2.2, primary())));
                    p.circle_filled(q, 4.0, primary());
                }
                if released {
                    if let Some(q) = latest {
                        let hit = agents.iter().rev().find(|a| egui::Rect::from_min_size(to_s(places[&a.id]), NODE * z).contains(q)).map(|a| a.id.clone());
                        if let Some(to) = hit {
                            actions.push(CAct::Wire(from, to));
                        }
                    }
                }
            }
            Some(CDrag::RoomWire(from)) => {
                let fr = frame_of(&from);
                if let Some(q) = latest {
                    let pts: Vec<Pos2> = room_route(fr, egui::Rect::from_center_size(from_s(q), Vec2::ZERO)).into_iter().map(to_s).collect();
                    p.extend(Shape::dashed_line(&rounded(&pts, 10.0 * z), Stroke::new(2.5, primary()), 10.0, 7.0));
                    if let Some(h) = frame_hover.as_ref().filter(|h| **h != from) {
                        let r = frame_of(h);
                        p.rect_stroke(egui::Rect::from_min_max(to_s(r.min), to_s(r.max)), 16.0 * z, Stroke::new(2.5, GOLD), StrokeKind::Inside);
                    }
                }
                if released {
                    if let Some(h) = frame_hover.clone().filter(|h| *h != from) {
                        actions.push(CAct::Link(from, h));
                    }
                }
            }
            _ => {}
        }
        if released || !ui.input(|i| i.pointer.any_down()) {
            if matches!(self.drag, Some(CDrag::Node(_)) | Some(CDrag::Room(_))) {
                self.dirty = true;
            }
            self.drag = None;
        }

        // apply what happened
        for act in actions {
            match act {
                CAct::Select(id) => {
                    let off = self.agent(&id).map(|a| a.office.clone());
                    if let Some(o) = off {
                        self.office = o;
                    }
                    let same = self.sel.as_deref() == Some(id.as_str());
                    self.select(if same { None } else { Some(id) });
                }
                CAct::Office(id) => self.office = id,
                CAct::Toggle(id, tog) => {
                    let ctx = ui.ctx().clone();
                    match tog {
                        Toggle::Start => {
                            if let Err(e) = self.start_office(&ctx, &id, now) {
                                self.canvas_note = Some((e, now));
                            }
                        }
                        Toggle::Pause => {
                            self.pause_office(&id);
                            self.canvas_note = Some((format!("Paused {}. Press Continue to pick up where it left off.", self.office_name(&id)), now));
                        }
                        Toggle::Continue => self.resume_office(&ctx, &id, now),
                    }
                }
                CAct::Hire(id) => {
                    self.office = id;
                    self.open_dialog(None, "researcher", None);
                }
                CAct::MoveNode(id, d) => {
                    let np = self.agent(&id).map(|a| self.node_pos(a));
                    if let (Some(np), Some(a)) = (np, self.agent_mut(&id)) {
                        a.pos = Some([np.x + d.x, np.y + d.y]);
                    }
                }
                CAct::MoveRoom(id, d) => {
                    let pl = self.places();
                    let fr = pl.frames.iter().find(|f| f.0 == id).map(|f| f.1).unwrap_or(egui::Rect::NOTHING);
                    let moved: Vec<(String, Pos2)> = self.crew(&id).iter().map(|a| (a.id.clone(), pl.nodes[&a.id])).collect();
                    for (aid, np) in moved {
                        if let Some(a) = self.agent_mut(&aid) {
                            a.pos = Some([np.x + d.x, np.y + d.y]);
                        }
                    }
                    if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == id) {
                        o.pos = Some([fr.min.x + d.x, fr.min.y + d.y]);
                    }
                }
                CAct::Wire(from, to) => self.connect(&from, &to, now),
                CAct::Cut(from, to) => {
                    if let Some(a) = self.agent_mut(&from) {
                        a.handoffs.retain(|h| *h != to);
                    }
                    self.dirty = true;
                }
                CAct::Link(a, b) => {
                    let on = !self.office_ref(&a).map(|o| o.links.contains(&b)).unwrap_or(false);
                    self.set_link(&a, &b, on);
                    self.canvas_note = Some((
                        if on { format!("Connected {} and {}: their agents can now pass work to each other.", self.office_name(&a), self.office_name(&b)) } else { format!("Disconnected {} and {}.", self.office_name(&a), self.office_name(&b)) },
                        now,
                    ));
                }
                CAct::Skill(id, skill) => {
                    if let Some(a) = self.agent_mut(&id) {
                        if !a.skills.contains(&skill) && a.skills.len() < 8 {
                            a.skills.push(skill);
                        }
                    }
                    self.dirty = true;
                    self.select(Some(id));
                }
            }
        }

        // controls in the corner: zoom, fit, second brain
        let bar = egui::Rect::from_min_size(rect.right_bottom() - vec2(312.0, 52.0), vec2(300.0, 38.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| {
            Frame::new().fill(surface()).stroke(Stroke::new(1.0, line())).corner_radius(19.0).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    if ui.small_button("−").on_hover_text("Zoom out").clicked() {
                        self.zoom_at(rect, (self.zoom / 1.2).clamp(0.4, 1.8));
                        self.canvas_auto = false;
                    }
                    ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).small().color(muted()));
                    if ui.small_button("+").on_hover_text("Zoom in").clicked() {
                        self.zoom_at(rect, (self.zoom * 1.2).clamp(0.4, 1.8));
                        self.canvas_auto = false;
                    }
                    if ui.small_button("Fit").on_hover_text("Show every room, and keep them in view").clicked() {
                        self.canvas_auto = true;
                    }
                    let brain = if self.brain.is_some() { "Second brain ●" } else { "Second brain" };
                    if ui.small_button(brain).on_hover_text("Connect or browse your second brain").clicked() {
                        self.server_open = true;
                    }
                });
            });
        });
        if let Some((note, t)) = self.canvas_note.clone() {
            if now - t < 4.0 {
                let g = ui.painter().layout_no_wrap(note, scene::semi(13.5), ink());
                let r = egui::Rect::from_center_size(rect.center_top() + vec2(0.0, 30.0), g.size() + vec2(28.0, 14.0));
                p.rect_filled(r, 16.0, surface());
                p.rect_stroke(r, 16.0, Stroke::new(1.0, line()), StrokeKind::Inside);
                p.galley(r.center() - g.size() / 2.0, g, ink());
                ui.ctx().request_repaint();
            } else {
                self.canvas_note = None;
            }
        }
        if self.store.agents.is_empty() {
            let g = ui.painter().layout_no_wrap("Press + in a room to hire your first agent.".into(), scene::semi(15.0), ink());
            let r = egui::Rect::from_center_size(rect.center_bottom() - vec2(0.0, 90.0), g.size() + vec2(28.0, 14.0));
            p.rect_filled(r, 18.0, surface());
            p.rect_stroke(r, 18.0, Stroke::new(1.0, line()), StrokeKind::Inside);
            p.galley(r.center() - g.size() / 2.0, g, ink());
        }
        // moving a node or room is not panning: keep fitting unless you've panned or zoomed
        if self.canvas_auto && !matches!(self.drag, Some(CDrag::Node(_)) | Some(CDrag::Room(_))) {
            self.fit_canvas(rect);
        }
    }

    /// Adds a hand-off arrow; connecting agents in different rooms connects the rooms too.
    fn connect(&mut self, from: &str, to: &str, now: f64) {
        let (Some(a), Some(b)) = (self.agent(from).cloned(), self.agent(to).cloned()) else { return };
        if from == to || Self::is_manager(&b) || Self::is_manager(&a) {
            return;
        }
        if a.handoffs.iter().any(|h| h == to) {
            return;
        }
        if a.office != b.office && !self.office_ref(&a.office).map(|o| o.links.contains(&b.office)).unwrap_or(false) {
            self.set_link(&a.office, &b.office, true);
            self.canvas_note = Some((format!("Also connected {} and {}.", self.office_name(&a.office), self.office_name(&b.office)), now));
        }
        if let Some(x) = self.agent_mut(from) {
            x.handoffs.push(to.to_string());
        }
        self.dirty = true;
    }

    fn zoom_at(&mut self, rect: egui::Rect, nz: f32) {
        let c = rect.center();
        let cc = (c - rect.min - self.pan) / self.zoom;
        self.zoom = nz;
        self.pan = c - rect.min - cc * nz;
    }

    /// Zooms and pans so every room fits on screen.
    fn fit_canvas(&mut self, rect: egui::Rect) {
        let mut b = egui::Rect::NOTHING;
        for (_, f) in self.places().frames {
            b = b.union(f);
        }
        if !b.is_positive() {
            return;
        }
        let margin = 40.0;
        let z = ((rect.width() - margin * 2.0) / b.width()).min((rect.height() - margin * 2.0 - 50.0) / b.height()).clamp(0.4, 1.15);
        let pan = rect.size() / 2.0 - b.center().to_vec2() * z - vec2(0.0, 20.0);
        // glide there, except on the first frame
        let k = if self.pan == Vec2::ZERO { 1.0 } else { 0.2 };
        self.zoom += (z - self.zoom) * k;
        self.pan += (pan - self.pan) * k;
    }

    fn select(&mut self, id: Option<String>) {
        if id != self.sel {
            self.tab = Tab::Task;
            self.chat_input.clear();
        }
        self.sel = id;
    }

    fn open_dialog(&mut self, editing: Option<String>, kind: &str, slot: Option<usize>) {
        let draft = match editing.as_ref().and_then(|id| self.agent(id)) {
            Some(a) => a.clone(),
            None => {
                if self.crew(&self.office).len() >= 8 {
                    return;
                }
                let mut a = self.new_agent(kind);
                a.slot = self.free_slot(&self.office, slot).unwrap_or(0);
                a
            }
        };
        self.dialog = Some(Dialog { editing, draft, search: String::new(), cat: None, pick: false });
    }

    // ---------- status ----------

    fn status(&self, id: &str) -> (String, Color32) {
        if self.held(id) {
            return ("Paused".into(), AMBER);
        }
        match self.rt.get(id) {
            Some(r) if r.busy => (
                match r.phase {
                    Phase::Reading => "Reading",
                    _ if !r.chat && self.brain.is_some() && self.agent(id).map(|a| self.ingests(a, &a.task)).unwrap_or(false) => "Ingesting",
                    Phase::Thinking if self.agent(id).map(Self::is_manager).unwrap_or(false) && !r.chat => "Planning",
                    Phase::Thinking => "Thinking",
                    Phase::Typing if r.chat => "Replying",
                    Phase::Typing => "Writing",
                    _ => "Working",
                }
                .into(),
                AMBER,
            ),
            Some(r) if r.pending.is_some() => ("Up next".into(), AMBER),
            Some(r) if r.phase == Phase::Error && r.err != "Stopped." => ("Needs attention".into(), RED),
            Some(r) if r.err == "Stopped." => ("Stopped".into(), muted()),
            Some(r) if r.finished => ("Done".into(), GREEN),
            _ => ("Idle".into(), muted()),
        }
    }

    fn working_in(&self, office: &str) -> usize {
        self.crew(office).iter().filter(|a| self.rt.get(&a.id).map(|r| r.busy).unwrap_or(false)).count()
    }

    // ---------- top bar ----------

    fn top_bar(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.horizontal(|ui| {
            if let Some(t) = &self.logo {
                let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                ui.painter().image(t.id(), r, egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            ui.label(RichText::new("Agent Studio").font(scene::bold(19.0)).color(brand()));
            ui.add_space(18.0);
            // office tabs
            let mut pick = None;
            for o in &self.store.offices {
                let on = o.id == self.office;
                let n = self.crew(&o.id).len();
                let w = self.working_in(&o.id);
                let accent = scene::ACCENTS[o.color % scene::ACCENTS.len()];
                let link = if o.links.is_empty() { "" } else { "↔ " };
                let label = if w > 0 { format!("{link}{}  ·  {w} working", o.name) } else { format!("{link}{}  ·  {n}", o.name) };
                let b = egui::Button::new(RichText::new(label).font(scene::semi(14.0)).color(if on { ink() } else { muted() }))
                    .fill(if on { tint(accent, 0.86) } else { Color32::TRANSPARENT })
                    .stroke(if on { Stroke::new(1.5, accent) } else { Stroke::new(1.0, line()) })
                    .corner_radius(18)
                    .min_size(vec2(0.0, 34.0));
                if ui.add(b).on_hover_text(if o.project.is_empty() { "No project set yet".to_string() } else { o.project.clone() }).clicked() {
                    pick = Some(o.id.clone());
                }
            }
            if let Some(p) = pick {
                if p != self.office {
                    self.office = p;
                    self.select(None);
                }
            }
            if self.store.offices.len() < data::MAX_OFFICES && ui.add(soft_btn("+ New office", primary())).on_hover_text("Open another office with its own crew and project").clicked() {
                self.add_office();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(soft_btn("Settings", muted())).clicked() {
                    self.settings_open = true;
                }
                let dark = ui.ctx().theme() == Theme::Dark;
                if theme_button(ui, dark).on_hover_text(if dark { "Switch to light mode" } else { "Switch to dark mode" }).clicked() {
                    self.store.settings.theme = if dark { "light".into() } else { "dark".into() };
                    ui.ctx().set_theme(theme_pref(&self.store.settings.theme));
                    self.dirty = true;
                }
                let unread = self.store.messages.len().saturating_sub(self.msg_seen);
                let shown = !self.store.settings.msg_collapsed;
                if chat_button(ui, if shown && self.msg_open { 0 } else { unread }, shown).clicked() {
                    self.set_msg_collapsed(shown);
                    if !shown {
                        self.msg_open = true;
                        self.msg_focus = true;
                    }
                }
                let n = self.crew(&self.office).len();
                if n <= 4 && ui.add(soft_btn("Starter crew", primary())).on_hover_text("A manager, researcher, writer and editor, wired to work together").clicked() {
                    self.starter_crew();
                }
                if ui.add_enabled(n < 8, primary_btn("+ Hire agent")).clicked() {
                    self.open_dialog(None, "researcher", None);
                }
                if !data::PROVIDERS.iter().any(|p| self.ready(p.key)) {
                    chip(ui, "Demo mode: add an API key in Settings", AMBER);
                }
                if let Some((a, t)) = &self.deleted {
                    if now - *t < 10.0 {
                        let name = a.name.clone();
                        if ui.button(format!("Undo: bring back {name}")).clicked() {
                            let mut a = a.clone();
                            if self.office_ref(&a.office).is_none() {
                                a.office = self.office.clone();
                            }
                            if let Some(s) = self.free_slot(&a.office, Some(a.slot)) {
                                a.slot = s;
                                self.office = a.office.clone();
                                self.sel = Some(a.id.clone());
                                self.store.agents.push(a);
                                self.dirty = true;
                            }
                            self.deleted = None;
                        }
                    }
                }
                if let Some(e) = &self.save_err {
                    ui.label(RichText::new(format!("Couldn't save: {e}")).color(RED).small());
                }
            });
        });
    }

    // ---------- side panel ----------

    fn side(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.horizontal(|ui| {
            for (t, label) in [(Side::Team, "Team"), (Side::Skills, "Skills"), (Side::Outputs, "Files")] {
                let on = self.side_tab == t;
                let b = egui::Button::new(RichText::new(label).font(scene::semi(14.0)).color(if on { Color32::WHITE } else { primary() }))
                    .fill(if on { primary() } else { tint(primary(), 0.9) })
                    .corner_radius(8)
                    .min_size(vec2(90.0, 30.0));
                if ui.add(b).clicked() {
                    self.side_tab = t;
                }
            }
        });
        ui.add_space(8.0);
        if self.side_tab == Side::Outputs {
            self.outputs_ui(ui, now);
            return;
        }
        if self.side_tab == Side::Skills {
            self.skills_ui(ui);
            return;
        }
        let office = self.office.clone();
        let Some(id) = self.sel.clone().filter(|id| self.agent(id).map(|a| a.office == office).unwrap_or(false)) else {
            self.sel = None;
            self.crew_list(ui, now);
            return;
        };
        self.detail(ui, &id, now);
    }

    /// Opens a saved output in the viewer window.
    fn view(&mut self, path: &std::path::Path) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let text = match std::fs::metadata(path) {
            Ok(m) if m.len() > 2_000_000 => "This file is too large to show here. Use Open to see it in another app.".to_string(),
            Ok(_) => match std::fs::read(path) {
                Ok(b) => String::from_utf8_lossy(&b).to_string(),
                Err(e) => format!("Couldn't read the file: {e}"),
            },
            Err(_) => "This file isn't in the outputs folder any more.".to_string(),
        };
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        let kind = match ext.as_str() {
            "docx" => Some("a Word document"),
            "xlsx" => Some("an Excel workbook"),
            "pdf" => Some("a PDF"),
            "zip" | "png" | "jpg" | "jpeg" | "gif" | "webp" => Some("a file this viewer can't show"),
            _ => None,
        };
        let text = match kind {
            Some(k) if std::fs::metadata(path).is_ok() => format!("This is {k}. Press Open to see it in its app, or Show in folder to find the file."),
            _ => text,
        };
        let code = !matches!(ext.as_str(), "md" | "txt");
        self.viewer = Some(Viewer { path: path.to_path_buf(), name, text, code, note: String::new() });
    }

    /// The Skills tab: the user's skill library.
    fn skills_ui(&mut self, ui: &mut egui::Ui) {
        let mut pick: Option<bool> = None;
        let mut remove: Option<String> = None;
        let mut view: Option<String> = None;
        let mut reload = false;
        heading(ui, "Skill library");
        ui.label(RichText::new("A skill is a Markdown file, usually SKILL.md, with instructions an agent follows. Add them here or drop files and folders anywhere on the window, then drag them into an agent's loadout when you hire or edit them.").small().color(muted()));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.add(primary_btn("Add skill files")).clicked() {
                pick = Some(false);
            }
            if ui.add(soft_btn("Add a folder", primary())).on_hover_text("Adds every SKILL.md inside it").clicked() {
                pick = Some(true);
            }
            if ui.button("Open folder").clicked() {
                let dir = data::skills_dir();
                let _ = std::fs::create_dir_all(&dir);
                let _ = data::open_path(&dir);
            }
            if ui.button("Refresh").on_hover_text("Re-read the library folder, if you changed files there").clicked() {
                reload = true;
            }
        });
        ui.label(RichText::new(&self.skills_note).small().color(primary()));
        ui.add_space(6.0);
        if self.skills.is_empty() {
            Frame::new().fill(card_bg()).corner_radius(10).inner_margin(Margin::same(14)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("No skills yet").font(scene::semi(14.0)).color(ink()));
                ui.label(RichText::new("Press Add skill files, or drop SKILL.md files or skill folders onto the window. They're copied into the app, so the originals can move.").small().color(muted()));
            });
        } else {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for k in &self.skills {
                    let users: Vec<String> = self.store.agents.iter().filter(|a| a.skills.contains(&k.id)).map(|a| a.name.clone()).collect();
                    let col = scene::cat_color(&k.cat);
                    Frame::new().fill(surface()).stroke(Stroke::new(1.0, line())).corner_radius(10).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 4.0, col);
                            ui.label(RichText::new(&k.name).font(scene::semi(14.0)).color(ink()));
                            ui.label(RichText::new(&k.cat).small().color(col));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Remove").clicked() {
                                    remove = Some(k.id.clone());
                                }
                                if ui.small_button("View").clicked() {
                                    view = Some(k.id.clone());
                                }
                            });
                        });
                        if !k.desc.is_empty() {
                            ui.label(RichText::new(&k.desc).small().color(muted()));
                        }
                        ui.label(RichText::new(if users.is_empty() { "Not loaded by any agent".to_string() } else { format!("Used by {}", users.join(", ")) }).small().color(if users.is_empty() { muted() } else { primary() }));
                    });
                    ui.add_space(4.0);
                }
            });
        }
        if let Some(folder) = pick {
            self.pick_skills(folder);
        }
        if let Some(id) = view {
            self.view(&data::skills_dir().join(&id).join("SKILL.md"));
            if let Some(v) = self.viewer.as_mut() {
                v.name = format!("Skill: {id}");
            }
        }
        if let Some(id) = remove {
            let note = match data::remove_skill(&id) {
                Ok(()) => format!("Removed {id}. Agents that had it keep the name but no longer use it."),
                Err(e) => format!("Couldn't remove {id}: {e}"),
            };
            self.reload_skills();
            self.skills_note = note;
        }
        if reload {
            self.skills_note.clear();
            self.reload_skills();
        }
    }

    fn outputs_ui(&mut self, ui: &mut egui::Ui, now: f64) {
        if let Some(dir) = self.folder_of(&self.office) {
            self.project_ui(ui, now, &dir);
            return;
        }
        if now - self.outputs_at > 3.0 {
            self.outputs = data::list_outputs();
            self.outputs_at = now;
        }
        let dir = data::outputs_dir();
        ui.horizontal(|ui| {
            heading(ui, "Outputs");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(soft_btn("Open folder", primary())).clicked() {
                    let _ = std::fs::create_dir_all(&dir);
                    if let Err(e) = data::open_path(&dir) {
                        self.out_note = format!("Couldn't open the folder: {e}");
                    }
                }
            });
        });
        ui.label(RichText::new(format!("Every finished task is saved in {} as a new file. Link a project folder in the Team tab's office card so agents update the same files instead.", data::short_path(&dir))).small().color(muted()));
        if !self.out_note.is_empty() {
            ui.label(RichText::new(&self.out_note).small().color(primary()));
        }
        ui.add_space(6.0);
        if self.outputs.is_empty() {
            ui.label(RichText::new("Nothing yet. Give an agent a task, and the result shows up here.").color(muted()));
            return;
        }
        let mut open: Option<std::path::PathBuf> = None;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for f in &self.outputs {
                let ext = f.name.rsplit('.').next().unwrap_or("").to_uppercase();
                let r = Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1.0, line()))
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            chip(ui, &ext, if ext == "MD" { TEAL } else { primary() });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&f.name).font(scene::semi(13.0)).color(ink()));
                                let kb = (f.size as f64 / 1024.0).max(0.1);
                                ui.label(RichText::new(format!("{} · {:.1} KB", data::ago(f.modified), kb)).small().color(muted()));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.clicked() {
                    open = Some(f.path.clone());
                }
                ui.add_space(4.0);
            }
        });
        if let Some(p) = open {
            self.view(&p);
        }
    }

    /// The Files tab for an office with a project folder: its files, newest first.
    fn project_ui(&mut self, ui: &mut egui::Ui, now: f64, dir: &std::path::Path) {
        if now - self.outputs_at > 3.0 {
            self.proj_files = project::list(dir, 2000);
            self.outputs_at = now;
        }
        let fname = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        ui.horizontal(|ui| {
            heading(ui, "Project files");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(soft_btn("Open folder", primary())).clicked() {
                    if let Err(e) = data::open_path(dir) {
                        self.out_note = format!("Couldn't open the folder: {e}");
                    }
                }
            });
        });
        ui.label(RichText::new(format!("{}'s agents read and update the files in {fname}. Before a file changes, its old version is kept in the hidden .agentstudio folder.", self.office_name(&self.office))).small().color(muted()));
        if !self.out_note.is_empty() {
            ui.label(RichText::new(&self.out_note).small().color(primary()));
        }
        ui.add_space(6.0);
        if self.proj_files.is_empty() {
            ui.label(RichText::new("The folder is empty. Give an agent a task, and the files it writes show up here.").color(muted()));
            return;
        }
        // who last touched each file
        let mut by: HashMap<String, String> = HashMap::new();
        for a in self.store.agents.iter().filter(|a| a.office == self.office) {
            for c in &a.changes {
                by.insert(c.rel.clone(), a.name.clone());
            }
        }
        let mut open: Option<std::path::PathBuf> = None;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for f in &self.proj_files {
                let ext = f.rel.rsplit_once('.').map(|x| x.1.to_uppercase()).unwrap_or_else(|| "FILE".into());
                let r = Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1.0, line()))
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            chip(ui, &ext, if ext == "MD" { TEAL } else { primary() });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&f.rel).font(scene::semi(13.0)).color(ink()));
                                let who = by.get(&f.rel).map(|n| format!(" · last changed by {n}")).unwrap_or_default();
                                ui.label(RichText::new(format!("{} · {}{who}", data::ago(f.modified), project::size_label(f.size))).small().color(muted()));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.clicked() {
                    open = Some(dir.join(&f.rel));
                }
                ui.add_space(4.0);
            }
        });
        if let Some(p) = open {
            self.view(&p);
        }
    }

    /// The second brain window: connect a second brain (a folder of notes) that agents look things up in.
    fn server_ui(&mut self, ctx: &egui::Context) {
        if !self.server_open {
            return;
        }
        let mut open = true;
        let mut pick = false;
        let mut reread = false;
        let mut disconnect = false;
        let mut view: Option<std::path::PathBuf> = None;
        egui::Window::new(RichText::new("Second brain").font(scene::bold(17.0)).color(ink()))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(520.0);
                ui.label(RichText::new("Second brain").font(scene::semi(15.0)));
                ui.label(
                    RichText::new("Connect your notes, such as an Obsidian vault, Logseq graph, or any folder of Markdown or text files. Before each task, agents find the notes that match it and use them in their work. The notes used are listed under the result. Your notes stay on this computer and are only read, never changed; the parts an agent uses are sent to its provider with the task.")
                        .small()
                        .color(muted()),
                );
                ui.add_space(8.0);
                match &self.brain {
                    Some(b) => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("●").color(GREEN));
                            ui.label(RichText::new(format!("{} · {} notes", self.brain_name(), b.notes.len())).font(scene::semi(14.0)));
                        });
                        ui.label(RichText::new(data::short_path(&b.root)).small().color(muted()));
                        let users = self.store.agents.iter().filter(|a| !a.no_brain).count();
                        ui.label(RichText::new(format!("{users} of {} agents use it. Turn it off for an agent in its settings.", self.store.agents.len())).small().color(muted()));
                    }
                    None if self.brain_rx.is_some() => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Reading notes...");
                        });
                    }
                    None => {
                        ui.label(RichText::new("No second brain connected.").font(scene::semi(14.0)));
                        if !self.brain_note.is_empty() {
                            ui.label(RichText::new(&self.brain_note).small().color(RED));
                        }
                    }
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let label = if self.brain.is_some() { "Change folder" } else { "Connect a folder" };
                    if ui.add_enabled(self.brain_rx.is_none(), primary_btn(label)).clicked() {
                        pick = true;
                    }
                    if self.brain.is_some() {
                        if ui.add_enabled(self.brain_rx.is_none(), egui::Button::new("Read again")).on_hover_text("Pick up notes you've added or changed").clicked() {
                            reread = true;
                        }
                        if ui.button("Open folder").clicked() {
                            if let Some(b) = &self.brain {
                                let _ = data::open_path(&b.root);
                            }
                        }
                        if ui.button("Disconnect").clicked() {
                            disconnect = true;
                        }
                    }
                });
                if let Some(b) = self.brain.clone() {
                    ui.add_space(10.0);
                    ui.label(RichText::new("Try a search").font(scene::semi(14.0)));
                    ui.add(TextEdit::singleline(&mut self.brain_query).desired_width(f32::INFINITY).hint_text("Type a task to see which notes an agent would use"));
                    if !self.brain_query.trim().is_empty() {
                        let hits = data::search_brain(&b, &self.brain_query, 5, 7000);
                        if hits.is_empty() {
                            ui.label(RichText::new("No matching notes.").small().color(muted()));
                        }
                        for h in hits {
                            if ui.link(h.title.clone()).on_hover_text(data::short_path(&h.path)).clicked() {
                                view = Some(h.path.clone());
                            }
                        }
                    }
                }
            });
        if pick {
            if let Some(dir) = rfd::FileDialog::new().set_title("Pick your second brain (a folder of notes)").pick_folder() {
                self.read_brain(dir.to_string_lossy().to_string());
            }
        }
        if reread {
            self.read_brain(self.store.settings.brain_dir.clone());
        }
        if disconnect {
            self.brain = None;
            self.brain_note.clear();
            self.store.settings.brain_dir.clear();
            self.dirty = true;
        }
        if let Some(p) = view {
            self.view(&p);
        }
        self.server_open = open;
    }

    fn viewer_ui(&mut self, ctx: &egui::Context) {
        let Some(v) = self.viewer.as_ref() else { return };
        let mut open = true;
        let mut note: Option<String> = None;
        let screen = ctx.content_rect();
        egui::Window::new(RichText::new(&v.name).font(scene::bold(15.0)).color(ink()))
            .id(egui::Id::unique("viewer"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(vec2((screen.width() - 120.0).min(820.0), (screen.height() - 140.0).min(620.0)))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.add(primary_btn("Open")).on_hover_text("Open with its default app").clicked() {
                        if let Err(e) = data::open_path(&v.path) {
                            note = Some(format!("Couldn't open it: {e}"));
                        }
                    }
                    if ui.add(soft_btn("Show in folder", primary())).clicked() {
                        if let Err(e) = data::show_in_folder(&v.path) {
                            note = Some(format!("Couldn't open the folder: {e}"));
                        }
                    }
                    if ui.add(soft_btn("Save to Downloads", primary())).clicked() {
                        note = Some(match data::download(&v.path) {
                            Ok(d) => format!("Saved a copy to {}", data::short_path(&d)),
                            Err(e) => format!("Couldn't save a copy: {e}"),
                        });
                    }
                    if ui.button("Copy text").clicked() {
                        ui.ctx().copy_text(v.text.clone());
                        note = Some("Copied.".into());
                    }
                });
                if !v.note.is_empty() {
                    ui.label(RichText::new(&v.note).small().color(primary()));
                }
                ui.add_space(6.0);
                Frame::new().fill(card_bg()).corner_radius(10).inner_margin(Margin::same(12)).stroke(Stroke::new(1.0, line())).show(ui, |ui| {
                    ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        let mut t = v.text.as_str();
                        let mut te = TextEdit::multiline(&mut t).desired_width(f32::INFINITY).frame(Frame::NONE);
                        if v.code {
                            te = te.code_editor();
                        }
                        ui.add(te);
                    });
                });
            });
        if let (Some(n), Some(v)) = (note, self.viewer.as_mut()) {
            v.note = n;
        }
        if !open {
            self.viewer = None;
        }
    }

    /// Links a project folder to an office: one you pick, or a new one made where you choose.
    fn link_folder(&mut self, office: &str, create: bool) -> bool {
        let Some(o) = self.office_ref(office) else { return false };
        let oname = o.name.clone();
        let name = if o.project.trim().is_empty() { o.name.clone() } else { o.project.trim().lines().next().unwrap_or("").chars().take(40).collect() };
        let title = if create { "Where should the new project folder go?" } else { "Pick the project folder" };
        let Some(picked) = rfd::FileDialog::new().set_title(title).pick_folder() else { return false };
        let dir = if create {
            match project::create(&picked, &name) {
                Ok(p) => p,
                Err(e) => {
                    self.folder_note = format!("Couldn't make the folder: {e}");
                    return false;
                }
            }
        } else {
            picked
        };
        let home = dirs::home_dir();
        if dir.parent().is_none() || home.as_deref() == Some(dir.as_path()) {
            self.folder_note = "Pick a folder for this project, not a whole drive or your home folder.".into();
            return false;
        }
        if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == office) {
            o.folder = dir.to_string_lossy().to_string();
            o.folder_asked = true;
        }
        self.dirty = true;
        self.outputs_at = -100.0;
        self.folder_note.clear();
        self.toast = Some((format!("{oname} now works in the folder {}.", dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), f64::NAN));
        true
    }

    /// Asks where an office should keep its work, the first time it gets a task.
    fn folder_ui(&mut self, ctx: &egui::Context, now: f64) {
        let Some((oid, held)) = self.ask_folder.as_ref() else { return };
        let oid = oid.clone();
        let n = held.len();
        let oname = self.office_name(&oid);
        let mut choice: Option<u8> = None;
        let modal = egui::Modal::new(Id::unique("folder")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(RichText::new(format!("Where should {oname} keep its work?")).font(scene::bold(18.0)).color(ink()));
            ui.add_space(6.0);
            ui.label("Link a project folder and the agents in this office work on the files in it: they read what's there and update the same files instead of making new ones each time.");
            ui.add_space(4.0);
            ui.label(RichText::new("Before an agent changes a file, the old version is kept, and you can undo an agent's changes. Agents only write inside this folder.").small().color(muted()));
            if n > 0 {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("{n} task{} will start once you choose.", if n == 1 { "" } else { "s" })).small().color(muted()));
            }
            if !self.folder_note.is_empty() {
                ui.label(RichText::new(&self.folder_note).small().color(RED));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.add(primary_btn("Link a folder...")).on_hover_text("Use a folder you already have, such as an existing project").clicked() {
                    choice = Some(0);
                }
                if ui.add(soft_btn("Create a new folder...", primary())).on_hover_text("Pick where it goes; it's named after the office's project").clicked() {
                    choice = Some(1);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new("Not now").color(muted())).frame(false)).on_hover_text("Save results to the Outputs folder instead. You can link a folder later in the office card.").clicked() {
                        choice = Some(2);
                    }
                });
            });
        });
        if modal.should_close() && choice.is_none() {
            choice = Some(2);
        }
        let go = match choice {
            Some(c @ (0 | 1)) => self.link_folder(&oid, c == 1),
            Some(_) => {
                if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == oid) {
                    o.folder_asked = true;
                }
                self.dirty = true;
                true
            }
            None => false,
        };
        if go {
            if let Some((_, held)) = self.ask_folder.take() {
                for (id, s) in held {
                    self.start(ctx, now, &id, s);
                }
            }
        }
    }

    fn office_card(&mut self, ui: &mut egui::Ui, now: f64) {
        let oid = self.office.clone();
        let accent = self.accent(&oid);
        let crew_n = self.crew(&oid).len();
        let manager = self.crew(&oid).into_iter().find(|a| Self::is_manager(a)).map(|a| (a.id.clone(), a.name.clone()));
        let can_delete = self.store.offices.len() > 1;
        let mut delete = false;
        let mut kick = false;
        let mut folder_act: Option<u8> = None;
        let mut kick_all = false;
        let mut toggles: Vec<(String, bool)> = vec![];
        let mut jump: Option<(String, String)> = None;
        let mine = self.office_ref(&oid).map(|o| o.links.clone()).unwrap_or_default();
        let others: Vec<(String, String, bool)> = self.store.offices.iter().filter(|o| o.id != oid).map(|o| (o.id.clone(), o.name.clone(), mine.contains(&o.id))).collect();
        // managers who would start if every connected office kicks off together
        let group: Vec<String> = std::iter::once(oid.clone()).chain(mine.iter().cloned()).collect();
        let managers: Vec<String> = group
            .iter()
            .filter(|g| self.office_ref(g).map(|o| !o.project.trim().is_empty()).unwrap_or(false))
            .filter_map(|g| self.crew(g).into_iter().find(|a| Self::is_manager(a)).map(|a| a.id.clone()))
            .filter(|id| !self.rt.get(id).map(|r| r.busy).unwrap_or(false))
            .collect();
        let mut feed: Vec<(String, String, String, String, u64)> = self
            .store
            .agents
            .iter()
            .filter(|a| mine.contains(&a.office) && a.out_at.is_some())
            .map(|a| (a.id.clone(), a.office.clone(), a.name.clone(), self.office_name(&a.office), a.out_at.unwrap_or(0)))
            .collect();
        feed.sort_by(|a, b| b.4.cmp(&a.4));
        feed.truncate(5);
        Frame::new().fill(tint(accent, 0.92)).stroke(Stroke::new(1.0, tint(accent, 0.6))).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let Some(o) = self.store.offices.iter_mut().find(|o| o.id == oid) else { return };
            ui.horizontal(|ui| {
                ui.label(RichText::new("Office").small().color(muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if can_delete {
                        let r = ui.add_enabled(crew_n == 0, egui::Button::new(RichText::new("Close office").small().color(RED)).frame(false));
                        if r.on_disabled_hover_text("Let this office's agents go first").clicked() {
                            delete = true;
                        }
                    }
                });
            });
            if ui.add(TextEdit::singleline(&mut o.name).font(scene::bold(18.0)).char_limit(28).frame(Frame::NONE).desired_width(f32::INFINITY)).changed() {
                self.dirty = true;
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Project").small().color(muted()));
            if ui.add(TextEdit::multiline(&mut o.project).desired_rows(2).desired_width(f32::INFINITY).hint_text("What is this office working on? Every agent here sees it.")).changed() {
                self.dirty = true;
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Project folder").small().color(muted()));
            let folder = std::path::PathBuf::from(o.folder.trim());
            if o.folder.trim().is_empty() {
                ui.horizontal_wrapped(|ui| {
                    if ui.add(soft_btn("Link a folder", primary())).on_hover_text("Agents here read and update the files in it").clicked() {
                        folder_act = Some(0);
                    }
                    if ui.add(soft_btn("Create a new folder", primary())).clicked() {
                        folder_act = Some(1);
                    }
                });
                ui.label(RichText::new("Until you link one, results are saved to Outputs as new files.").small().color(muted()));
            } else {
                let fname = folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| o.folder.clone());
                ui.horizontal_wrapped(|ui| {
                    let col = if folder.is_dir() { ink() } else { RED };
                    ui.label(RichText::new(fname.clone()).font(scene::semi(13.5)).color(col)).on_hover_text(data::short_path(&folder));
                    if ui.small_button("Open").clicked() {
                        folder_act = Some(2);
                    }
                    if ui.small_button("Change").clicked() {
                        folder_act = Some(0);
                    }
                    if ui.small_button("Unlink").on_hover_text("Agents go back to saving in Outputs. Nothing in the folder is deleted.").clicked() {
                        folder_act = Some(3);
                    }
                });
                if !folder.is_dir() {
                    ui.label(RichText::new("Can't find this folder. Link it again, or pick another.").small().color(RED));
                }
            }
            ui.add_space(6.0);
            match &manager {
                Some((mid, mname)) => {
                    let busy = self.rt.get(mid).map(|r| r.busy).unwrap_or(false);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!busy && !o.project.trim().is_empty(), primary_btn(&format!("Kick off with {mname}"))).on_hover_text("The manager plans the project and hands each teammate their part").clicked() {
                            kick = true;
                        }
                        if busy {
                            ui.label(RichText::new(format!("{mname} is planning...")).small().color(AMBER));
                        }
                    });
                }
                None => {
                    ui.label(RichText::new("Hire a Manager to split this project across the team. Without one, start agents one at a time.").small().color(muted()));
                }
            }
            if !others.is_empty() {
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new("Connected offices").font(scene::semi(13.5)));
                ui.label(RichText::new("Connect offices working on different parts of the same project. They see each other's work, can hand off to each other, and managers can assign across them.").small().color(muted()));
                ui.horizontal_wrapped(|ui| {
                    for (id, name, on) in &others {
                        let mut v = *on;
                        if ui.checkbox(&mut v, name.as_str()).changed() {
                            toggles.push((id.clone(), v));
                        }
                    }
                });
                if !mine.is_empty() {
                    let n = managers.len();
                    let r = ui.add_enabled(n > 1, soft_btn(&format!("Kick off all connected offices ({n} manager{})", if n == 1 { "" } else { "s" }), primary()));
                    if r.on_disabled_hover_text("Needs a manager and a project in at least two connected offices").on_hover_text("Every connected office's manager plans their part at the same time").clicked() {
                        kick_all = true;
                    }
                    if !feed.is_empty() {
                        ui.label(RichText::new("Latest from connected offices").small().color(muted()));
                        for (aid, ooid, name, oname, at) in &feed {
                            let r = ui.add(egui::Button::new(RichText::new(format!("{name} · {oname} · {}", data::ago(*at))).small().color(primary())).frame(false));
                            if r.on_hover_text("Open their work").clicked() {
                                jump = Some((ooid.clone(), aid.clone()));
                            }
                        }
                    }
                }
            }
        });
        for (id, on) in toggles {
            self.set_link(&oid, &id, on);
        }
        if kick_all {
            let ctx = ui.ctx().clone();
            for mid in managers {
                self.start(&ctx, now, &mid, Start { task: String::new(), from: None, depth: 0, chat: false, msg: false });
            }
        }
        if let Some((o, a)) = jump {
            self.office = o;
            self.select(Some(a));
        }
        match folder_act {
            Some(c @ (0 | 1)) => {
                self.link_folder(&oid, c == 1);
                if !self.folder_note.is_empty() {
                    self.toast = Some((std::mem::take(&mut self.folder_note), f64::NAN));
                }
            }
            Some(2) => {
                if let Some(d) = self.folder_of(&oid) {
                    let _ = data::open_path(&d);
                }
            }
            Some(3) => {
                if let Some(o) = self.store.offices.iter_mut().find(|o| o.id == oid) {
                    o.folder.clear();
                    o.folder_asked = true;
                }
                self.dirty = true;
            }
            _ => {}
        }
        if kick {
            if let Some((mid, _)) = manager {
                let ctx = ui.ctx().clone();
                self.start(&ctx, now, &mid, Start { task: String::new(), from: None, depth: 0, chat: false, msg: false });
            }
        }
        if delete {
            self.store.offices.retain(|o| o.id != oid);
            for o in self.store.offices.iter_mut() {
                o.links.retain(|l| *l != oid);
            }
            self.office = self.store.offices[0].id.clone();
            self.dirty = true;
        }
    }

    fn crew_list(&mut self, ui: &mut egui::Ui, now: f64) {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.office_card(ui, now);
            ui.add_space(12.0);
            let crew: Vec<Agent> = self.crew(&self.office).into_iter().cloned().collect();
            if crew.is_empty() {
                heading(ui, "No one here yet");
                ui.label(RichText::new("Hire agents with the + in a room. Give each a role, instructions, an icon and skills from your library, then connect them on the canvas so work flows from one to the next.").color(muted()));
            } else {
                heading(ui, "Team");
                ui.label(RichText::new("Pick an agent here or on the canvas to give them a task. Drag a skill onto an agent to load it.").small().color(muted()));
            }
            ui.add_space(6.0);
            let mut pick = None;
            for a in &crew {
                let (st, col) = self.status(&a.id);
                let r = card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        agent_icon(ui.painter(), rect, a, self.progress(&a.id, now).1, now);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&a.name).font(scene::semi(15.5)).color(ink()));
                            let mut sub = a.role.clone();
                            if Self::is_manager(a) {
                                sub.push_str("  →  whole team");
                            } else {
                                let to: Vec<String> = a.handoffs.iter().filter_map(|h| self.agent(h)).map(|h| h.name.clone()).collect();
                                if !to.is_empty() {
                                    sub.push_str(&format!("  →  {}", to.join(", ")));
                                }
                            }
                            ui.label(RichText::new(sub).small().color(muted()));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| chip(ui, &st, col));
                    });
                });
                if r.clicked() {
                    pick = Some(a.id.clone());
                }
            }
            if let Some(p) = pick {
                self.select(Some(p));
            }
            if crew.len() < 8 {
                ui.add_space(12.0);
                heading(ui, "Quick hire");
                let mut chosen = None;
                ui.horizontal_wrapped(|ui| {
                    for k in data::KINDS.iter().filter(|k| k.key != "custom") {
                        if ui.add(soft_btn(k.role, primary())).on_hover_text(k.ins).clicked() {
                            chosen = Some(k.key);
                        }
                    }
                });
                if let Some(k) = chosen {
                    self.open_dialog(None, k, None);
                }
            }
            ui.add_space(12.0);
            ui.label(RichText::new(&self.skills_note).small().color(muted()));
        });
    }

    fn detail(&mut self, ui: &mut egui::Ui, id: &str, now: f64) {
        let a = self.agent(id).unwrap().clone();
        let (st, col) = self.status(id);
        let busy = self.rt.get(id).map(|r| r.busy).unwrap_or(false);
        let is_chat_run = self.rt.get(id).map(|r| r.chat).unwrap_or(false);
        if ui.add(egui::Button::new(RichText::new("←  Team").color(muted())).frame(false)).clicked() {
            self.select(None);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
            agent_icon(ui.painter(), rect, &a, self.progress(id, now).1, now);
            ui.vertical(|ui| {
                ui.label(RichText::new(&a.name).font(scene::bold(20.0)).color(ink()));
                ui.label(RichText::new(&a.role).color(muted()));
                let pv = Self::provider_of(&a);
                let line = if pv == "anthropic" {
                    let m = if a.model.is_empty() { self.store.settings.model.clone() } else { a.model.clone() };
                    let e = if a.effort.is_empty() { self.store.settings.effort.clone() } else { a.effort.clone() };
                    format!("{} · {e} effort", data::model_name(&m))
                } else if pv == "claude-code" {
                    let m = if a.model.is_empty() { self.store.settings.model.clone() } else { a.model.clone() };
                    format!("Claude Code · {}", data::model_name(&m))
                } else {
                    let none = if Self::is_cli(pv) { "default model" } else { "no model picked" };
                    let m = if a.model.is_empty() { none.to_string() } else { a.model.clone() };
                    format!("{} · {m}", data::provider(pv).short)
                };
                let warn = !self.ready(pv) || (pv != "anthropic" && !Self::is_cli(pv) && a.model.is_empty());
                ui.label(RichText::new(if warn { format!("{line} · demo until set up") } else { line }).small().color(if warn { AMBER } else { muted() }));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| chip(ui, &st, col));
        });
        ui.label(RichText::new(&a.ins).small().color(muted()));
        ui.add_space(4.0);
        let mut remove = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Skills").font(scene::semi(13.0)).color(ink()));
            if a.skills.is_empty() {
                ui.label(RichText::new("None loaded. Edit the agent or drag a skill onto them on the canvas.").small().color(muted()));
            }
            for s in &a.skills {
                let cat = self.skill(s).map(|k| k.cat.clone()).unwrap_or_default();
                if skill_chip(ui, s, scene::cat_color(&cat)).clicked() {
                    remove = Some(s.clone());
                }
            }
        });
        if let Some(s) = remove {
            if let Some(x) = self.agent_mut(id) {
                x.skills.retain(|k| *k != s);
                self.dirty = true;
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (t, label) in [(Tab::Task, "Task"), (Tab::Chat, "Chat")] {
                let on = self.tab == t;
                let r = ui.add(egui::Button::new(RichText::new(label).font(scene::semi(14.5)).color(if on { ink() } else { muted() })).frame(false).min_size(vec2(64.0, 32.0)));
                if on {
                    ui.painter().line_segment([r.rect.left_bottom(), r.rect.right_bottom()], Stroke::new(2.5, primary()));
                }
                if r.clicked() {
                    self.tab = t;
                }
            }
        });
        ui.separator();
        let bottom_h = 52.0;
        let h = (ui.available_height() - bottom_h).max(200.0);
        ui.allocate_ui(vec2(ui.available_width(), h), |ui| match self.tab {
            Tab::Task => self.task_tab(ui, id, &a, busy && !is_chat_run, busy, now),
            Tab::Chat => self.chat_tab(ui, id, &a, busy, is_chat_run, now),
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Edit agent and skills").clicked() {
                self.open_dialog(Some(id.to_string()), &a.kind, None);
            }
            if ui.add(egui::Button::new(RichText::new("Let go").color(RED))).clicked() {
                self.stop(id, now);
                self.store.agents.retain(|x| x.id != id);
                for x in self.store.agents.iter_mut() {
                    x.handoffs.retain(|h| h != id);
                }
                self.rt.remove(id);
                self.flights.retain(|f| f.to_id != id);
                self.deleted = Some((a.clone(), now));
                self.sel = None;
                self.dirty = true;
            }
        });
    }

    fn task_tab(&mut self, ui: &mut egui::Ui, id: &str, a: &Agent, running: bool, busy: bool, now: f64) {
        let manager = Self::is_manager(a);
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new("Task").font(scene::semi(14.0)));
            let mut task = a.task.clone();
            let hint = if manager { "Leave empty to plan the office project".to_string() } else { format!("What should {} work on?", a.name) };
            let r = ui.add(TextEdit::multiline(&mut task).desired_rows(3).desired_width(f32::INFINITY).hint_text(hint));
            if r.changed() {
                if let Some(x) = self.agent_mut(id) {
                    x.task = task.clone();
                }
                self.dirty = true;
            }
            ui.add_space(4.0);
            if manager {
                ui.label(RichText::new("Plans first, then hands each teammate their part. Their tasks are filled in from the plan.").small().color(muted()));
            } else {
                ui.horizontal(|ui| {
                    ui.label("When done, pass the result to");
                    let names: Vec<String> = a.handoffs.iter().filter_map(|h| self.agent(h)).map(|h| h.name.clone()).collect();
                    let cur = if names.is_empty() { "No one".to_string() } else { names.join(", ") };
                    let mut flip: Option<String> = None;
                    let mut clear = false;
                    egui::ComboBox::from_id_salt("handoff").selected_text(cur).show_ui(ui, |ui| {
                        if ui.selectable_label(a.handoffs.is_empty(), "No one").clicked() {
                            clear = true;
                        }
                        for o in self.reach(&a.office).into_iter().filter(|o| o.id != id && !Self::is_manager(o)) {
                            let wh = if o.office != a.office { format!("  ({})", self.office_name(&o.office)) } else { String::new() };
                            if ui.selectable_label(a.handoffs.contains(&o.id), format!("{} · {}{wh}", o.name, o.role)).clicked() {
                                flip = Some(o.id.clone());
                            }
                        }
                    });
                    if clear || flip.is_some() {
                        if let Some(x) = self.agent_mut(id) {
                            if clear {
                                x.handoffs.clear();
                            }
                            if let Some(f) = flip {
                                if let Some(k) = x.handoffs.iter().position(|h| *h == f) {
                                    x.handoffs.remove(k);
                                } else {
                                    x.handoffs.push(f);
                                }
                            }
                        }
                        self.dirty = true;
                    }
                });
                ui.label(RichText::new("Tip: you can also drag from the dot on the right of a node to another agent on the canvas.").small().color(muted()));
            }
            let mut web = a.web;
            let claude = Self::provider_of(&a) == "anthropic";
            if ui
                .add_enabled(claude, egui::Checkbox::new(&mut web, "Search the web for current facts"))
                .on_disabled_hover_text("Web search works with Claude models only")
                .changed()
            {
                if let Some(x) = self.agent_mut(id) {
                    x.web = web;
                }
                self.dirty = true;
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let label = if a.out.is_empty() { if manager { "Plan and delegate" } else { "Start work" } } else { "Run again" };
                if ui.add_enabled(!busy, primary_btn(label)).clicked() {
                    let ctx = ui.ctx().clone();
                    self.start(&ctx, now, id, Start { task: task.clone(), from: None, depth: 0, chat: false, msg: false });
                }
                if ui.add_enabled(running, egui::Button::new("Stop")).clicked() {
                    self.stop(id, now);
                }
                if let Some(f) = self.rt.get(id).filter(|r| r.busy).and_then(|r| r.from.clone()) {
                    ui.label(RichText::new(format!("Picked up work from {f}")).small().color(primary()));
                }
            });
            ui.add_space(8.0);
            self.steps(ui, id, a);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(if manager { "Plan" } else { "Result" }).font(scene::semi(14.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Copy").clicked() {
                        let t = self.result_text(id, a);
                        ui.ctx().copy_text(t);
                    }
                });
            });
            let text = self.result_text(id, a);
            let empty = a.out.is_empty() && !running && self.rt.get(id).map(|r| r.err.is_empty()).unwrap_or(true);
            Frame::new().fill(card_bg()).corner_radius(10).inner_margin(Margin::same(12)).stroke(Stroke::new(1.0, line())).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(120.0);
                if empty {
                    ui.label(RichText::new(format!("No results yet. Give {} a task and press {}.", a.name, if manager { "Plan and delegate" } else { "Start work" })).color(muted()));
                } else {
                    let mut t = text.as_str();
                    ui.add(TextEdit::multiline(&mut t).desired_width(f32::INFINITY).frame(Frame::NONE));
                }
            });
            if !running && !a.sources.is_empty() {
                ui.label(RichText::new("Sources").font(scene::semi(14.0)));
                for (u, t) in &a.sources {
                    match u.strip_prefix("note:") {
                        Some(path) => {
                            if ui.link(format!("Note: {t}")).on_hover_text("A note from your second brain. Click to read it.").clicked() {
                                self.view(std::path::Path::new(path));
                            }
                        }
                        None => {
                            ui.hyperlink_to(t, u);
                        }
                    }
                }
            }
            if !running {
                if let Some(t) = a.out_at {
                    ui.label(RichText::new(format!("Finished {}{}", data::ago(t), if a.demo { " · demo run" } else { "" })).small().color(muted()));
                }
                if !a.changes.is_empty() {
                    let dir = self.folder_of(&a.office);
                    let mut undo = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("In the project folder:").small().color(muted()));
                        for c in &a.changes {
                            let what = if c.conflict {
                                "saved beside it: someone else changed the file meanwhile"
                            } else if c.backup.is_empty() {
                                "new file"
                            } else {
                                "updated; the old version is kept"
                            };
                            let tag = if c.conflict { " (copy)" } else if c.backup.is_empty() { " (new)" } else { " (updated)" };
                            if ui.link(RichText::new(format!("{}{tag}", c.rel)).small()).on_hover_text(what).clicked() {
                                if let Some(d) = &dir {
                                    self.view(&d.join(&c.rel));
                                }
                            }
                        }
                        if dir.is_some() && ui.small_button("Undo").on_hover_text("Put these files back the way they were before this task").clicked() {
                            undo = true;
                        }
                    });
                    if undo {
                        if let Some(d) = dir {
                            let note = match project::undo(&d, &a.changes) {
                                Ok(n) => format!("Undid {}'s changes to {n} file{}.", a.name, if n == 1 { "" } else { "s" }),
                                Err(e) => format!("Couldn't undo everything: {e}"),
                            };
                            self.toast = Some((note, f64::NAN));
                            if let Some(x) = self.agent_mut(&a.id) {
                                x.changes.clear();
                                x.out_files.clear();
                            }
                            self.outputs_at = -100.0;
                            self.dirty = true;
                        }
                    }
                } else if !a.out_files.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Saved to Outputs:").small().color(muted()));
                        for n in &a.out_files {
                            if ui.link(RichText::new(n).small()).on_hover_text("View it").clicked() {
                                self.view(&data::outputs_dir().join(n));
                            }
                        }
                    });
                } else if a.demo && self.folder_of(&a.office).is_some() {
                    ui.label(RichText::new("Demo runs don't write to your project folder.").small().color(muted()));
                }
            }
        });
    }

    fn result_text(&self, id: &str, a: &Agent) -> String {
        match self.rt.get(id) {
            Some(r) if r.busy && !r.chat => {
                if r.text.is_empty() {
                    format!("{} is {}...", a.name, if r.phase == Phase::Thinking { "thinking" } else { "getting started" })
                } else {
                    r.text.clone()
                }
            }
            Some(r) if !r.err.is_empty() && !r.chat => format!("{}{}", r.err, if a.out.is_empty() { String::new() } else { format!("\n\nLast result:\n{}", a.out) }),
            _ => a.out.clone(),
        }
    }

    fn steps(&self, ui: &mut egui::Ui, id: &str, a: &Agent) {
        let mut st: Vec<(&str, &str)> = vec![("read", "Read brief")];
        st.extend([("think", "Think"), ("write", "Write"), ("done", "Done")]);
        let rt = self.rt.get(id).filter(|r| !r.chat);
        let cur = match rt {
            Some(r) if r.busy => match r.phase {
                Phase::Reading => "read",
                Phase::Thinking => "think",
                _ => "write",
            },
            Some(r) if r.finished => "done",
            None if !a.out.is_empty() => "done",
            _ => "",
        };
        let ci = st.iter().position(|s| s.0 == cur);
        let w = (ui.available_width() - 4.0 * (st.len() as f32 - 1.0)) / st.len() as f32;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (i, (_, label)) in st.iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                let (c, tc) = match ci {
                    Some(c) if c == i && cur != "done" => (GOLD, ink()),
                    Some(c) if i <= c => (primary(), ink()),
                    _ => (line(), muted()),
                };
                ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, vec2(w, 4.0)), 2.0, c);
                ui.painter().text(rect.left_top() + vec2(2.0, 9.0), Align2::LEFT_TOP, *label, FontId::proportional(12.5), tc);
            }
        });
    }

    fn chat_tab(&mut self, ui: &mut egui::Ui, id: &str, a: &Agent, busy: bool, chat_run: bool, now: f64) {
        let input_h = 92.0;
        let h = (ui.available_height() - input_h).max(120.0);
        ScrollArea::vertical().max_height(h).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            if a.chat.is_empty() {
                ui.label(RichText::new(format!(
                    "Say hi to {}. They know their role, their office's project, their skills{}, so you can ask about their work, give feedback or brainstorm.",
                    a.name,
                    if a.out.is_empty() { "" } else { " and their last result" }
                )).color(muted()));
            }
            let maxw = ui.available_width() * 0.85;
            for m in &a.chat {
                bubble(ui, &m.text, m.user, maxw);
            }
            if let Some(r) = self.rt.get(id).filter(|r| r.busy && r.chat) {
                let t = if r.text.is_empty() { format!("{} is thinking...", a.name) } else { r.text.clone() };
                bubble(ui, &t, false, maxw);
            }
            if let Some(r) = self.rt.get(id).filter(|r| !r.busy && r.chat && !r.err.is_empty() && r.err != "Stopped.") {
                ui.label(RichText::new(&r.err).color(RED));
            }
        });
        ui.add_space(6.0);
        let mut send = false;
        ui.horizontal(|ui| {
            let r = ui.add_sized(
                vec2(ui.available_width() - 80.0, 56.0),
                TextEdit::multiline(&mut self.chat_input).hint_text(format!("Message {}...", a.name)).return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
            );
            if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift) {
                send = true;
            }
            if ui.add_enabled(!busy, primary_btn("Send")).clicked() {
                send = true;
            }
        });
        ui.horizontal(|ui| {
            if busy && !chat_run {
                ui.label(RichText::new(format!("{} is busy with a task. Chat once they finish.", a.name)).small().color(AMBER));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!busy && !a.chat.is_empty(), egui::Button::new("Clear chat")).clicked() {
                    if let Some(x) = self.agent_mut(id) {
                        x.chat.clear();
                    }
                    self.dirty = true;
                }
            });
        });
        let text = self.chat_input.trim().to_string();
        if send && !busy && !text.is_empty() {
            self.chat_input.clear();
            if let Some(x) = self.agent_mut(id) {
                x.chat.push(Msg { user: true, text });
                if x.chat.len() > 80 {
                    let n = x.chat.len() - 80;
                    x.chat.drain(0..n);
                }
            }
            self.dirty = true;
            let ctx = ui.ctx().clone();
            self.start(&ctx, now, id, Start { task: String::new(), from: None, depth: 0, chat: true, msg: false });
        }
    }

    // ---------- hire / edit dialog ----------

    fn dialog_ui(&mut self, ctx: &egui::Context, now: f64) {
        let Some(mut d) = self.dialog.take() else { return };
        let mut close = false;
        let mut save = false;
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).min(980.0);
        // the skill list gives up height first, so the buttons stay on short screens
        let lib_h = (screen.height() - 690.0).clamp(80.0, 270.0);
        let modal = egui::Modal::new(Id::unique("hire")).show(ctx, |ui| {
            ui.set_width(width);
            let t = if d.editing.is_some() { format!("Edit {}", d.draft.name) } else { format!("Hire an agent for {}", self.cur_office().name) };
            ui.label(RichText::new(t).font(scene::bold(20.0)).color(ink()));
            ui.add_space(6.0);
            ui.horizontal_top(|ui| {
                // left: identity and look
                ui.allocate_ui(vec2(300.0, 560.0), |ui| {
                    ui.vertical(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(300.0, 150.0), Sense::hover());
                        ui.painter().rect_filled(rect, 14.0, panel());
                        // show the icon going through its moods
                        let mood = match ((now / 2.4) as u64) % 4 {
                            0 => scene::Mood::Idle,
                            1 => scene::Mood::Busy,
                            2 => scene::Mood::Done,
                            _ => scene::Mood::Waiting,
                        };
                        agent_icon(ui.painter(), egui::Rect::from_center_size(rect.center() - vec2(0.0, 8.0), vec2(96.0, 96.0)), &d.draft, mood, now);
                        let cols = self.skill_cols(&d.draft);
                        for (i, c) in cols.iter().take(8).enumerate() {
                            ui.painter().circle_filled(pos2(rect.center().x - (cols.len().min(8) as f32 - 1.0) * 7.0 + i as f32 * 14.0, rect.bottom() - 14.0), 4.5, *c);
                        }
                        ui.label("Name");
                        ui.add(TextEdit::singleline(&mut d.draft.name).char_limit(24).desired_width(300.0));
                        ui.label("Role");
                        let mut kind = d.draft.kind.clone();
                        egui::ComboBox::from_id_salt("kind").width(300.0).selected_text(data::kind(&kind).role).show_ui(ui, |ui| {
                            for k in data::KINDS {
                                ui.selectable_value(&mut kind, k.key.to_string(), k.role);
                            }
                        });
                        if kind != d.draft.kind {
                            let old = data::kind(&d.draft.kind);
                            let new = data::kind(&kind);
                            if d.draft.ins.trim().is_empty() || d.draft.ins == old.ins {
                                d.draft.ins = new.ins.into();
                            }
                            let olds: Vec<String> = old.skills.iter().map(|s| s.to_string()).collect();
                            if d.draft.skills.is_empty() || d.draft.skills == olds {
                                d.draft.skills = new.skills.iter().filter(|s| self.skill(s).is_some()).map(|s| s.to_string()).collect();
                            }
                            d.draft.role = new.role.into();
                            d.draft.web = new.web;
                            // a penguin still in its old role's outfit changes into the new one
                            if (d.draft.hat, d.draft.specs, d.draft.item) == data::outfit(old.key) {
                                (d.draft.hat, d.draft.specs, d.draft.item) = data::outfit(new.key);
                            }
                            d.draft.kind = kind;
                        }
                        ui.label("Instructions");
                        ui.add(TextEdit::multiline(&mut d.draft.ins).desired_rows(3).desired_width(300.0));
                        // the penguin's outfit
                        let pick = |ui: &mut egui::Ui, label: &str, salt: &str, names: &[&str], v: &mut u8| {
                            ui.horizontal(|ui| {
                                ui.add_sized(vec2(64.0, 20.0), egui::Label::new(label));
                                if ui.small_button("‹").clicked() {
                                    *v = ((*v as usize + names.len() - 1) % names.len()) as u8;
                                }
                                egui::ComboBox::from_id_salt(salt).width(150.0).selected_text(names[*v as usize % names.len()]).show_ui(ui, |ui| {
                                    for (i, n) in names.iter().enumerate() {
                                        ui.selectable_value(v, i as u8, *n);
                                    }
                                });
                                if ui.small_button("›").clicked() {
                                    *v = ((*v as usize + 1) % names.len()) as u8;
                                }
                            });
                        };
                        pick(ui, "Hat", "hat", &scene::HATS, &mut d.draft.hat);
                        pick(ui, "Eyewear", "specs", &scene::SPECS, &mut d.draft.specs);
                        pick(ui, "Holding", "item", &scene::ITEMS, &mut d.draft.item);
                        ui.label("Scarf colour");
                        ui.horizontal_wrapped(|ui| {
                            for c in data::SHIRTS {
                                if swatch(ui, c, d.draft.shirt == c) {
                                    d.draft.shirt = c;
                                }
                            }
                        });
                    });
                });
                ui.add_space(16.0);
                // right: skills
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Skill library").font(scene::bold(16.0)).color(brand()));
                        ui.label(RichText::new(format!("{} skill{} · drag into the loadout, or double-click", self.skills.len(), if self.skills.len() == 1 { "" } else { "s" })).small().color(muted()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("+ Add skills").on_hover_text("Pick SKILL.md or other .md files. You can also drop files or folders onto the window.").clicked() {
                                d.pick = true;
                            }
                        });
                    });
                    if self.skills.is_empty() {
                        Frame::new().fill(card_bg()).corner_radius(10).inner_margin(Margin::same(12)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("No skills yet").font(scene::semi(14.0)).color(ink()));
                            ui.label(RichText::new("A skill is a Markdown file (usually SKILL.md) with instructions an agent should follow. Press + Add skills, or drop SKILL.md files or skill folders anywhere on the window. They're copied into the app, so the originals can move.").small().color(muted()));
                        });
                    }
                    ui.add(TextEdit::singleline(&mut d.search).hint_text("Search skills").desired_width(f32::INFINITY));
                    let mut cats: Vec<String> = vec![];
                    for s in &self.skills {
                        if !cats.contains(&s.cat) {
                            cats.push(s.cat.clone());
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(d.cat.is_none(), "All").clicked() {
                            d.cat = None;
                        }
                        for c in &cats {
                            let on = d.cat.as_deref() == Some(c.as_str());
                            if ui.selectable_label(on, RichText::new(c).color(scene::cat_color(c))).clicked() {
                                d.cat = if on { None } else { Some(c.clone()) };
                            }
                        }
                    });
                    ui.add_space(4.0);
                    let q = d.search.to_lowercase();
                    let mut add: Option<String> = None;
                    ScrollArea::vertical().id_salt("lib").max_height(lib_h).auto_shrink([false, false]).show(ui, |ui| {
                        for s in self.skills.iter().filter(|s| {
                            d.cat.as_ref().map(|c| *c == s.cat).unwrap_or(true)
                                && (q.is_empty() || s.name.to_lowercase().contains(&q) || s.desc.to_lowercase().contains(&q))
                        }) {
                            let loaded = d.draft.skills.contains(&s.id);
                            let col = scene::cat_color(&s.cat);
                            let r = ui.dnd_drag_source(Id::unique(("skill", &s.id)), SkillDrag(s.id.clone()), |ui| {
                                Frame::new()
                                    .fill(if loaded { card_bg() } else { surface() })
                                    .stroke(Stroke::new(1.0, if loaded { line() } else { tint(col, 0.55) }))
                                    .corner_radius(8)
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                                            ui.painter().circle_filled(dot.center(), 4.0, col);
                                            ui.label(RichText::new(&s.name).font(scene::semi(14.0)).color(if loaded { muted() } else { ink() }));
                                            ui.label(RichText::new(&s.cat).small().color(col));
                                            if loaded {
                                                ui.label(RichText::new("loaded").small().color(muted()));
                                            }
                                        });
                                        let short: String = s.desc.chars().take(110).collect();
                                        ui.label(RichText::new(if s.desc.chars().count() > 110 { format!("{short}...") } else { short }).small().color(muted()));
                                    });
                            });
                            let resp = r.response.on_hover_text(&s.desc);
                            if resp.double_clicked() {
                                add = Some(s.id.clone());
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Loadout").font(scene::bold(14.0)).color(primary()));
                        ui.label(RichText::new(format!("{}/8 · click a chip to remove", d.draft.skills.len())).small().color(muted()));
                    });
                    let mut remove = None;
                    let (_, dropped) = ui.dnd_drop_zone::<SkillDrag, ()>(
                        Frame::new().fill(tint(primary(), 0.94)).stroke(Stroke::new(1.5, tint(primary(), 0.45))).corner_radius(10).inner_margin(Margin::same(10)),
                        |ui| {
                            ui.set_min_size(vec2(ui.available_width(), 64.0));
                            if d.draft.skills.is_empty() {
                                ui.label(RichText::new("Drag skills here. Each one is added to the agent's instructions.").color(muted()));
                            }
                            ui.horizontal_wrapped(|ui| {
                                for s in &d.draft.skills {
                                    let cat = self.skill(s).map(|k| k.cat.clone()).unwrap_or_default();
                                    if skill_chip(ui, s, scene::cat_color(&cat)).clicked() {
                                        remove = Some(s.clone());
                                    }
                                }
                            });
                        },
                    );
                    if let Some(p) = dropped {
                        add = Some(p.0.clone());
                    }
                    if let Some(s) = add {
                        if !d.draft.skills.contains(&s) && d.draft.skills.len() < 8 {
                            d.draft.skills.push(s);
                        }
                    }
                    if let Some(s) = remove {
                        d.draft.skills.retain(|k| *k != s);
                    }
                    ui.label(RichText::new(&self.skills_note).small().color(muted()));
                    let pv = Self::provider_of(&d.draft);
                    let anthropic = pv == "anthropic";
                    ui.add_enabled_ui(anthropic, |ui| {
                        ui.checkbox(&mut d.draft.web, "Search the web for current facts")
                            .on_disabled_hover_text("Web search works with Claude models only");
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Provider").font(scene::semi(14.0)));
                        let mut np = pv.to_string();
                        egui::ComboBox::from_id_salt("dprov").width(170.0).selected_text(data::provider(pv).name).show_ui(ui, |ui| {
                            for p in data::PROVIDERS {
                                let label = if self.ready(p.key) { p.name.to_string() } else { format!("{} · not set up", p.name) };
                                ui.selectable_value(&mut np, p.key.to_string(), label);
                            }
                        });
                        if np != pv {
                            d.draft.provider = if np == "anthropic" { String::new() } else { np.clone() };
                            d.draft.model = if Self::claude_models(&np) {
                                self.store.settings.model.clone()
                            } else if Self::is_cli(&np) {
                                String::new()
                            } else {
                                self.store.settings.models.get(&np).and_then(|m| m.first().cloned()).unwrap_or_default()
                            };
                        }
                        ui.label(RichText::new("Model").font(scene::semi(14.0)));
                        if Self::claude_models(pv) {
                            let cur = data::MODELS.iter().find(|m| m.0 == d.draft.model).map(|m| format!("{} · {}", m.1, m.2)).unwrap_or_else(|| d.draft.model.clone());
                            egui::ComboBox::from_id_salt("dmodel").width(220.0).selected_text(cur).show_ui(ui, |ui| {
                                for (id, name, what) in data::MODELS {
                                    ui.selectable_value(&mut d.draft.model, id.to_string(), format!("{name} · {what}"));
                                }
                            });
                        } else {
                            let list = self.store.settings.models.get(pv).cloned().unwrap_or_default();
                            if Self::is_cli(pv) {
                                ui.add(TextEdit::singleline(&mut d.draft.model).desired_width(220.0).hint_text("empty = the tool's default"));
                            } else if list.is_empty() {
                                ui.add(TextEdit::singleline(&mut d.draft.model).desired_width(220.0).hint_text("model id"));
                            } else {
                                let cur = if d.draft.model.is_empty() { "Pick a model".to_string() } else { d.draft.model.clone() };
                                egui::ComboBox::from_id_salt("dmodel").width(220.0).selected_text(cur).height(320.0).show_ui(ui, |ui| {
                                    for m in &list {
                                        ui.selectable_value(&mut d.draft.model, m.clone(), m);
                                    }
                                });
                            }
                        }
                    });
                    if anthropic {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Effort").font(scene::semi(14.0)));
                            egui::ComboBox::from_id_salt("deffort").width(90.0).selected_text(d.draft.effort.clone()).show_ui(ui, |ui| {
                                for e in data::EFFORTS {
                                    ui.selectable_value(&mut d.draft.effort, e.to_string(), *e);
                                }
                            });
                            ui.label(RichText::new("Higher effort thinks longer and costs more. Medium suits most tasks.").small().color(muted()));
                        });
                    } else if Self::is_cli(pv) && !self.ready(pv) {
                        ui.label(RichText::new(format!("{} isn't installed on this computer, so this agent runs the demo. {}", data::provider(pv).short, data::provider(pv).setup)).small().color(AMBER));
                    } else if Self::is_cli(pv) {
                        ui.label(RichText::new("Uses your subscription sign-in, no API key. Replies come in larger chunks and count toward your plan's usage limits.").small().color(muted()));
                    } else if !self.ready(pv) {
                        ui.label(RichText::new(format!("{} isn't set up yet, so this agent runs the demo. Add it in Settings, then press Load models.", data::provider(pv).name)).small().color(AMBER));
                    } else if self.store.settings.models.get(pv).map(|m| m.is_empty()).unwrap_or(true) {
                        ui.label(RichText::new("Type a model id, or press Load models in Settings to pick from a list.").small().color(muted()));
                    }
                    let has_brain = self.brain.is_some();
                    let mut use_brain = !d.draft.no_brain;
                    let cb = ui.add_enabled(has_brain, egui::Checkbox::new(&mut use_brain, "Look things up in the second brain"));
                    if cb.on_disabled_hover_text("Connect a second brain first: press Second brain at the bottom right of the canvas").changed() {
                        d.draft.no_brain = !use_brain;
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Result file").font(scene::semi(14.0)));
                        egui::ComboBox::from_id_salt("dfmt").width(200.0).height(360.0).selected_text(export::label(&d.draft.fmt)).show_ui(ui, |ui| {
                            ui.label(RichText::new("Documents and data").small().color(muted()));
                            for (e, l) in export::DOC_FORMATS {
                                let cur = export::norm(&d.draft.fmt) == *e;
                                if ui.selectable_label(cur, *l).clicked() {
                                    d.draft.fmt = if *e == "md" { String::new() } else { e.to_string() };
                                }
                            }
                            ui.separator();
                            ui.label(RichText::new("Code").small().color(muted()));
                            for (e, l, _) in export::CODE_FORMATS {
                                if ui.selectable_label(d.draft.fmt == *e, *l).clicked() {
                                    d.draft.fmt = e.to_string();
                                }
                            }
                        });
                        ui.label(RichText::new("A task can ask for another, e.g. \"as a PDF\" or \"in Python\".").small().color(muted()));
                    });
                    if d.draft.kind == "manager" {
                        let mut can = !d.draft.no_hire;
                        if ui.checkbox(&mut can, "Can hire teammates when the project needs a role nobody covers").changed() {
                            d.draft.no_hire = !can;
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if d.editing.is_some() { "Save" } else { "Hire" };
                if ui.add_enabled(!d.draft.name.trim().is_empty(), primary_btn(label)).clicked() {
                    save = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        if d.pick {
            d.pick = false;
            self.pick_skills(false);
        }
        if modal.should_close() {
            close = true;
        }
        if save {
            d.draft.name = d.draft.name.trim().to_string();
            match &d.editing {
                Some(id) => {
                    if let Some(a) = self.agent_mut(id) {
                        let (slot, office, chat, out) = (a.slot, a.office.clone(), a.chat.clone(), a.out.clone());
                        *a = d.draft.clone();
                        a.slot = slot;
                        a.office = office;
                        a.chat = chat;
                        a.out = out;
                    }
                    if d.draft.kind == "manager" {
                        // managers delegate instead of handing off, and are never a hand-off target
                        let id = id.clone();
                        if let Some(a) = self.agent_mut(&id) {
                            a.handoffs.clear();
                        }
                        for x in self.store.agents.iter_mut() {
                            x.handoffs.retain(|h| *h != id);
                        }
                    }
                }
                None => {
                    let office = self.office.clone();
                    if let Some(s) = self.free_slot(&office, Some(d.draft.slot)) {
                        d.draft.slot = s;
                        d.draft.office = office;
                        d.draft.created = data::now_secs();
                        self.sel = Some(d.draft.id.clone());
                        self.tab = Tab::Task;
                        self.store.agents.push(d.draft.clone());
                    }
                }
            }
            self.dirty = true;
        } else if !close {
            self.dialog = Some(d);
        }
    }

    fn settings_ui(&mut self, ctx: &egui::Context) {
        let mut open = self.settings_open;
        let mut load: Option<&'static str> = None;
        let mut recheck = false;
        let notes = self.model_notes.clone();
        let clis = self.clis.clone();
        egui::Window::new(RichText::new("Settings").font(scene::bold(17.0)).color(ink()))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
              let max_h = (ctx.content_rect().height() - 140.0).max(240.0);
              ScrollArea::vertical().max_height(max_h).min_scrolled_height(max_h.min(600.0)).auto_shrink([false, true]).show(ui, |ui| {
                let s = &mut self.store.settings;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Appearance").font(scene::semi(15.0)));
                    for (k, l) in [("light", "Light"), ("dark", "Dark"), ("system", "Same as system")] {
                        if ui.selectable_label(s.theme == k, l).clicked() && s.theme != k {
                            s.theme = k.into();
                            ctx.set_theme(theme_pref(k));
                            self.dirty = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Providers").font(scene::semi(15.0)));
                ui.label(RichText::new(format!(
                    "Add a key for each provider you want to use, or use a subscription you already pay for through the providers marked (subscription). Press Load models to see what's available. Pick each agent's provider and model when you hire or edit them. Keys are saved in plain text in {}. An empty key falls back to its environment variable.",
                    data::short_path(&data::data_path())
                )).small().color(muted()));
                ui.add_space(4.0);
                egui::Grid::new("providers").num_columns(4).spacing(vec2(8.0, 6.0)).show(ui, |ui| {
                    for p in data::PROVIDERS {
                        if !p.cli.is_empty() {
                            ui.label(p.name).on_hover_text(p.setup);
                            match clis.get(p.key).cloned().flatten() {
                                Some(path) => {
                                    ui.label(RichText::new(format!("Found {}, no key needed", p.cli)).color(GREEN)).on_hover_text(data::short_path(&path));
                                }
                                None => {
                                    ui.label(RichText::new(format!("{} not installed", p.cli)).color(AMBER)).on_hover_text(p.setup);
                                }
                            }
                            if ui.button("Check again").on_hover_text("Look for the tool again after installing it").clicked() {
                                recheck = true;
                            }
                            ui.label(RichText::new("uses your sign-in").small().color(muted())).on_hover_text(p.setup);
                            ui.end_row();
                            continue;
                        }
                        ui.label(p.name);
                        let env_set = !p.env.is_empty() && std::env::var(p.env).map(|v| !v.trim().is_empty()).unwrap_or(false);
                        let hint = if env_set { format!("using {}", p.env) } else { p.key_hint.to_string() };
                        let field = match p.key {
                            "ollama" => ui.add_sized([230.0, 24.0], TextEdit::singleline(&mut s.ollama_url).hint_text(p.base)),
                            "anthropic" => ui.add_sized([230.0, 24.0], TextEdit::singleline(&mut s.api_key).password(true).hint_text(hint)),
                            _ => ui.add_sized([230.0, 24.0], TextEdit::singleline(s.keys.entry(p.key.to_string()).or_default()).password(true).hint_text(hint)),
                        };
                        if field.changed() {
                            self.dirty = true;
                        }
                        if p.key == "anthropic" {
                            ui.label(RichText::new(format!("{} Claude models", data::MODELS.len())).small().color(muted())).on_hover_text("Built in: no need to load them");
                            ui.label("");
                        } else {
                            if ui.button("Load models").clicked() {
                                load = Some(p.key);
                            }
                            let n = s.models.get(p.key).map(|m| m.len()).unwrap_or(0);
                            let note = notes.get(p.key).cloned().unwrap_or_else(|| if n > 0 { format!("{n} models saved") } else { String::new() });
                            let bad = !note.is_empty() && !note.contains("model") && note != "Loading...";
                            ui.label(RichText::new(note).small().color(if bad { RED } else { muted() }));
                        }
                        ui.end_row();
                    }
                });
                ui.add_space(4.0);
                let missing: Vec<&data::Provider> = data::PROVIDERS.iter().filter(|p| !p.cli.is_empty() && clis.get(p.key).map(|c| c.is_none()).unwrap_or(true)).collect();
                if !missing.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Use a subscription instead of a key").font(scene::semi(14.0)));
                    for p in missing {
                        ui.label(RichText::new(format!("{}: {}", p.name, p.setup)).small().color(muted()));
                    }
                    ui.label(RichText::new("Then press Check again. Grok has no official tool that uses a subscription, so it needs an API key.").small().color(muted()));
                }
                ui.label(RichText::new("Get keys at console.anthropic.com, platform.openai.com, aistudio.google.com and console.x.ai. Ollama runs models on your own computer and needs no key. Web search and effort work with Claude models only. Skills are managed in the Skills tab.").small().color(muted()));
              });
            });
        if let Some(p) = load {
            self.load_models(p, ctx);
        }
        if recheck {
            self.clis = Self::detect_clis();
        }

        self.settings_open = open;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        DARK_ON.store(ctx.theme() == Theme::Dark, Ordering::Relaxed);
        self.tick(&ctx, now);
        // skills dropped onto the window go into the library
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() {
            self.import(dropped);
        }
        if let Some((_, t)) = self.toast.as_mut() {
            if t.is_nan() {
                *t = now + 6.0;
            }
        }
        if self.toast.as_ref().map(|(_, t)| now > *t).unwrap_or(false) {
            self.toast = None;
        }
        egui::Panel::top("top")
            .frame(Frame::new().fill(panel()).inner_margin(Margin::symmetric(16, 10)).stroke(Stroke::new(1.0, line())))
            .show(ui, |ui| self.top_bar(ui, now));
        egui::Panel::right("side")
            .default_size(420.0)
            .size_range(340.0..=620.0)
            .resizable(true)
            .frame(Frame::new().fill(panel()).inner_margin(Margin::same(16)).stroke(Stroke::new(1.0, line())))
            .show(ui, |ui| self.side(ui, now));
        // added after the side panel, so it sits under the canvas only
        let folded = self.store.settings.msg_collapsed;
        egui::Panel::bottom("messages")
            .frame(Frame::new().fill(panel()).inner_margin(if folded { Margin::symmetric(16, 5) } else { Margin::symmetric(16, 10) }).stroke(Stroke::new(1.0, line())))
            .show(ui, |ui| self.message_bar(ui, now));
        egui::CentralPanel::default().frame(Frame::new().fill(pal().bg)).show(ui, |ui| self.canvas_ui(ui, now));
        if self.dialog.is_some() {
            self.dialog_ui(&ctx, now);
        }
        if self.settings_open {
            self.settings_ui(&ctx);
        }
        self.viewer_ui(&ctx);
        self.server_ui(&ctx);
        self.folder_ui(&ctx, now);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
            let r = ctx.content_rect();
            p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(45, 18, 78, 170));
            p.rect_stroke(r.shrink(14.0), 16.0, Stroke::new(3.0, scene::GOLD), egui::StrokeKind::Inside);
            p.text(r.center(), Align2::CENTER_CENTER, "Drop skills to add them to your library", scene::bold(26.0), Color32::WHITE);
        }
        if let Some((msg, _)) = &self.toast {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("toast")));
            let r = ctx.content_rect();
            let g = p.layout(msg.clone(), scene::semi(14.0), Color32::WHITE, 560.0);
            let br = egui::Rect::from_center_size(egui::pos2(r.center().x, r.bottom() - 60.0), g.size() + vec2(32.0, 18.0));
            p.rect_filled(br, 12.0, Color32::from_rgb(45, 18, 78));
            p.galley(br.min + vec2(16.0, 9.0), g, Color32::WHITE);
            ctx.request_repaint();
        }
        if self.dirty && now - self.last_save > 0.8 {
            self.dirty = false;
            self.last_save = now;
            self.save_err = data::save(&self.store).err();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = data::save(&self.store);
    }
}

// ---------- helpers ----------

/// A path of right-angle turns from an out dot `a` (on the right of `ra`) to an in dot `b`
/// (on the left of `rb`). Going forward it turns halfway across; going back to the left it
/// leaves to the right, runs between or below the nodes, and comes in from the left.
fn route(a: Pos2, b: Pos2, ra: egui::Rect, rb: egui::Rect) -> Vec<Pos2> {
    let stub = 18.0;
    if b.x >= a.x + stub * 2.0 {
        if (a.y - b.y).abs() < 0.5 {
            return vec![a, b];
        }
        let xm = (a.x + b.x) / 2.0;
        return vec![a, pos2(xm, a.y), pos2(xm, b.y), b];
    }
    let ym = if rb.top() > ra.bottom() + 8.0 {
        (ra.bottom() + rb.top()) / 2.0
    } else if rb.bottom() < ra.top() - 8.0 {
        (rb.bottom() + ra.top()) / 2.0
    } else {
        ra.bottom().max(rb.bottom()) + 18.0
    };
    let (x1, x2) = (a.x + stub, b.x - stub);
    vec![a, pos2(x1, a.y), pos2(x1, ym), pos2(x2, ym), pos2(x2, b.y), b]
}

/// A right-angle path between two room frames, from facing edge to facing edge.
fn room_route(a: egui::Rect, b: egui::Rect) -> Vec<Pos2> {
    let (pa, pb) = edge_points(a, b);
    if (pa.x - pb.x).abs() < 0.5 || (pa.y - pb.y).abs() < 0.5 {
        return vec![pa, pb];
    }
    // leaving through a top or bottom edge: down, across, down; through a side: across, down, across
    if pa.y == a.bottom() || pa.y == a.top() {
        let ym = (pa.y + pb.y) / 2.0;
        vec![pa, pos2(pa.x, ym), pos2(pb.x, ym), pb]
    } else {
        let xm = (pa.x + pb.x) / 2.0;
        vec![pa, pos2(xm, pa.y), pos2(xm, pb.y), pb]
    }
}

/// Rounds the corners of a path of straight segments.
fn rounded(pts: &[Pos2], radius: f32) -> Vec<Pos2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for w in pts.windows(3) {
        let (a, c, b) = (w[0], w[1], w[2]);
        let r = radius.min(a.distance(c) / 2.0).min(b.distance(c) / 2.0);
        if r < 0.5 {
            out.push(c);
            continue;
        }
        let q1 = c + (a - c).normalized() * r;
        let q2 = c + (b - c).normalized() * r;
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let u = 1.0 - t;
            out.push(pos2(u * u * q1.x + 2.0 * u * t * c.x + t * t * q2.x, u * u * q1.y + 2.0 * u * t * c.y + t * t * q2.y));
        }
    }
    out.push(*pts.last().unwrap());
    out
}

/// The point a fraction `k` of the way along a path.
fn along(pts: &[Pos2], k: f32) -> Pos2 {
    let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * k.clamp(0.0, 1.0);
    for w in pts.windows(2) {
        let d = w[0].distance(w[1]);
        if left <= d && d > 0.0 {
            return w[0] + (w[1] - w[0]) * (left / d);
        }
        left -= d;
    }
    *pts.last().unwrap_or(&Pos2::ZERO)
}

/// Whether `q` is within `d` of the path.
fn near_path(pts: &[Pos2], q: Pos2, d: f32) -> bool {
    pts.windows(2).any(|w| {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let t = if ab.length_sq() > 0.0 { ((q - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
        (a + ab * t).distance(q) < d
    })
}

/// Where a link between two room frames meets each frame: the facing edges.
fn edge_points(a: egui::Rect, b: egui::Rect) -> (Pos2, Pos2) {
    let mid = |lo1: f32, hi1: f32, lo2: f32, hi2: f32, c1: f32, c2: f32| {
        let (lo, hi) = (lo1.max(lo2), hi1.min(hi2));
        if lo < hi { ((lo + hi) / 2.0, (lo + hi) / 2.0) } else { (c1, c2) }
    };
    if b.top() > a.bottom() || a.top() > b.bottom() {
        let (xa, xb) = mid(a.left(), a.right(), b.left(), b.right(), a.center().x, b.center().x);
        if b.top() > a.bottom() { (pos2(xa, a.bottom()), pos2(xb, b.top())) } else { (pos2(xa, a.top()), pos2(xb, b.bottom())) }
    } else {
        let (ya, yb) = mid(a.top(), a.bottom(), b.top(), b.bottom(), a.center().y, b.center().y);
        if b.left() > a.center().x { (pos2(a.right(), ya), pos2(b.left(), yb)) } else { (pos2(a.left(), ya), pos2(b.right(), yb)) }
    }
}

fn look(a: &Agent) -> scene::Look {
    scene::Look { hat: a.hat, specs: a.specs, item: a.item }
}

/// Draws an agent's animated pixel penguin to fill `rect`.
fn agent_icon(p: &egui::Painter, rect: egui::Rect, a: &Agent, mood: scene::Mood, now: f64) {
    let r = rect.width().min(rect.height()) * 0.33;
    let c = rect.center() + vec2(-r * 0.2, r * 0.2);
    let seed = a.id.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) as f32 / u32::MAX as f32;
    scene::icon(p, c, r, look(a), scene::rgb(a.shirt), mood, now, seed);
}

fn heading(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).font(scene::bold(16.0)).color(ink()));
}

fn primary_btn(t: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(t.to_string()).font(scene::semi(14.0)).color(Color32::WHITE))
        .fill(primary())
        .stroke(Stroke::NONE)
        .corner_radius(8)
        .min_size(vec2(0.0, 34.0))
}

/// A speech bubble with three dots, drawn so it shows on every computer (no emoji font needed).
fn chat_icon(p: &egui::Painter, c: egui::Pos2, size: f32, col: Color32, fill: Color32) {
    let w = size;
    let h = size * 0.74;
    let body = egui::Rect::from_center_size(c - vec2(0.0, size * 0.08), vec2(w, h));
    let tail = vec![pos2(body.left() + w * 0.2, body.bottom() - 1.0), pos2(body.left() + w * 0.44, body.bottom() - 1.0), pos2(body.left() + w * 0.16, body.bottom() + size * 0.24)];
    p.add(egui::Shape::convex_polygon(tail, fill, Stroke::new(size * 0.09, col)));
    p.rect(body, size * 0.26, fill, Stroke::new(size * 0.09, col), StrokeKind::Middle);
    // cover the tail's top edge so bubble and tail read as one shape
    p.line_segment([pos2(body.left() + w * 0.2 + 1.5, body.bottom()), pos2(body.left() + w * 0.44 - 1.5, body.bottom())], Stroke::new(size * 0.1, fill));
    for i in -1..=1 {
        p.circle_filled(body.center() + vec2(i as f32 * w * 0.24, 0.0), size * 0.075, col);
    }
}

/// A small chevron: pointing up to open something, down to fold it away.
fn chevron(p: &egui::Painter, c: egui::Pos2, up: bool, col: Color32) {
    let d = if up { -1.0 } else { 1.0 };
    let pts = vec![c + vec2(-6.0, -3.0 * d), c + vec2(0.0, 3.0 * d), c + vec2(6.0, -3.0 * d)];
    p.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
}

/// The top bar's Messages button: a chat bubble, the word, and a badge for new replies.
fn chat_button(ui: &mut egui::Ui, unread: usize, open: bool) -> egui::Response {
    let font = scene::semi(14.0);
    let g = ui.painter().layout_no_wrap("Messages".into(), font, primary());
    let size = vec2(g.size().x + 50.0, 34.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover = resp.hovered();
    let fill = if open { tint(primary(), 0.78) } else if hover { tint(primary(), 0.84) } else { tint(primary(), 0.9) };
    ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, tint(primary(), 0.65)), StrokeKind::Inside);
    chat_icon(ui.painter(), pos2(rect.left() + 20.0, rect.center().y + 1.0), 18.0, primary(), surface());
    ui.painter().galley(pos2(rect.left() + 36.0, rect.center().y - g.size().y / 2.0), g, primary());
    if unread > 0 {
        let c = pos2(rect.right() - 2.0, rect.top() + 2.0);
        let t = if unread > 9 { "9+".to_string() } else { unread.to_string() };
        let bg = ui.painter().layout_no_wrap(t, scene::bold(11.0), Color32::WHITE);
        let r = egui::Rect::from_center_size(c, vec2((bg.size().x + 10.0).max(18.0), 18.0));
        ui.painter().rect_filled(r, 9.0, scene::CORAL);
        ui.painter().galley(r.center() - bg.size() / 2.0, bg, Color32::WHITE);
    }
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text("Send a task to one office, one agent or all offices at once")
}

/// A round button with a moon (to go dark) or a sun (to go light).
fn theme_button(ui: &mut egui::Ui, dark: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    let p = ui.painter();
    let fill = if resp.hovered() { tint(muted(), 0.8) } else { tint(muted(), 0.9) };
    p.rect(rect, 8.0, fill, Stroke::new(1.0, tint(muted(), 0.65)), StrokeKind::Inside);
    let c = rect.center();
    if dark {
        let col = Color32::from_rgb(250, 204, 92);
        p.circle_filled(c, 5.0, col);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let d = vec2(a.cos(), a.sin());
            p.line_segment([c + d * 7.5, c + d * 10.0], Stroke::new(1.8, col));
        }
    } else {
        let col = Color32::from_rgb(70, 62, 110);
        p.circle_filled(c, 8.0, col);
        p.circle_filled(c + vec2(4.0, -3.5), 7.0, fill);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn soft_btn(t: &str, c: Color32) -> egui::Button<'static> {
    egui::Button::new(RichText::new(t.to_string()).font(scene::semi(14.0)).color(fg(c)))
        .fill(tint(c, 0.9))
        .stroke(Stroke::new(1.0, tint(c, 0.65)))
        .corner_radius(8)
        .min_size(vec2(0.0, 34.0))
}

fn chip(ui: &mut egui::Ui, t: &str, c: Color32) {
    let g = ui.painter().layout_no_wrap(t.to_string(), scene::semi(12.5), deep(c, 0.85));
    let (rect, _) = ui.allocate_exact_size(g.size() + vec2(20.0, 8.0), Sense::hover());
    ui.painter().rect_filled(rect, rect.height() / 2.0, tint(c, 0.85));
    ui.painter().circle_filled(pos2(rect.left() + 8.0, rect.center().y), 3.0, c);
    ui.painter().galley(rect.min + vec2(14.0, 4.0), g, fg(c));
}

fn skill_chip(ui: &mut egui::Ui, t: &str, c: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(format!("{t}  ×")).small().color(deep(c, 0.8)))
            .fill(tint(c, 0.86))
            .stroke(Stroke::new(1.0, tint(c, 0.5)))
            .corner_radius(12),
    )
    .on_hover_text("Remove this skill")
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let r = Frame::new().fill(surface()).stroke(Stroke::new(1.0, line())).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    let resp = ui.interact(r.response.rect, r.response.id.with("click"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_stroke(r.response.rect, 10.0, Stroke::new(1.5, primary()), StrokeKind::Inside);
    }
    resp
}

fn bubble(ui: &mut egui::Ui, text: &str, user: bool, maxw: f32) {
    let layout = if user { Layout::right_to_left(Align::TOP) } else { Layout::left_to_right(Align::TOP) };
    ui.with_layout(layout, |ui| {
        Frame::new()
            .fill(if user { primary() } else { card_bg() })
            .stroke(Stroke::new(1.0, if user { primary() } else { line() }))
            .corner_radius(CornerRadius { nw: 12, ne: 12, sw: if user { 12 } else { 3 }, se: if user { 3 } else { 12 } })
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_max_width(maxw);
                ui.add(egui::Label::new(RichText::new(text).color(if user { Color32::WHITE } else { ink() })).wrap());
            });
    });
    ui.add_space(4.0);
}

fn swatch(ui: &mut egui::Ui, c: [u8; 3], on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let p = ui.painter();
    p.circle_filled(rect.center(), 10.0, scene::rgb(c));
    if on {
        p.circle_stroke(rect.center(), 12.5, Stroke::new(2.0, primary()));
    } else if r.hovered() {
        p.circle_stroke(rect.center(), 12.5, Stroke::new(1.0, muted()));
    }
    r.clicked()
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("inter".into(), Arc::new(FontData::from_static(include_bytes!("../assets/Inter-Regular.ttf"))));
    fonts.font_data.insert("inter-sb".into(), Arc::new(FontData::from_static(include_bytes!("../assets/Inter-SemiBold.ttf"))));
    fonts.font_data.insert("inter-b".into(), Arc::new(FontData::from_static(include_bytes!("../assets/Inter-Bold.ttf"))));
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
        f.insert(0, "inter".into());
    }
    let with = |first: &str| {
        let mut v = vec![first.to_string()];
        v.extend(fallback.iter().cloned());
        v
    };
    fonts.families.insert(FontFamily::Name("semi".into()), with("inter-sb"));
    fonts.families.insert(FontFamily::Name("bold".into()), with("inter-b"));
    ctx.set_fonts(fonts);
    ctx.style_mut_of(Theme::Light, |s| themed(s, &LIGHT));
    ctx.style_mut_of(Theme::Dark, |s| themed(s, &DARK));
}

/// Fonts, spacing and colors for one theme.
fn themed(s: &mut egui::Style, p: &Pal) {
    use egui::TextStyle::*;
    s.text_styles.insert(Body, FontId::proportional(14.5));
    s.text_styles.insert(Button, FontId::proportional(14.0));
    s.text_styles.insert(Small, FontId::proportional(12.5));
    s.text_styles.insert(Heading, FontId::new(20.0, FontFamily::Name("bold".into())));
    s.spacing.item_spacing = vec2(8.0, 7.0);
    s.spacing.button_padding = vec2(12.0, 6.0);
    s.spacing.interact_size.y = 30.0;
    let mix = |c: Color32, k: f32| {
        let f = |v: u8, t: u8| (v as f32 + (t as f32 - v as f32) * k) as u8;
        Color32::from_rgb(f(c.r(), p.base.r()), f(c.g(), p.base.g()), f(c.b(), p.base.b()))
    };
    let v = &mut s.visuals;
    v.panel_fill = p.panel;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.line);
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.card;
    v.hyperlink_color = p.primary;
    v.override_text_color = Some(p.ink);
    v.selection.bg_fill = mix(p.primary, 0.72);
    v.selection.stroke = Stroke::new(1.0, p.primary);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.noninteractive.weak_bg_fill = p.panel;
    v.widgets.inactive.bg_fill = p.button;
    v.widgets.inactive.weak_bg_fill = p.button;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.line);
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, mix(p.primary, 0.3));
    v.widgets.active.bg_fill = p.hover;
    v.widgets.active.weak_bg_fill = p.hover;
    v.widgets.active.bg_stroke = Stroke::new(1.5, p.primary);
    v.widgets.open.bg_fill = p.hover;
    v.widgets.open.weak_bg_fill = p.hover;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
}

/// Light, dark or the system's choice, from the saved setting.
fn theme_pref(t: &str) -> egui::ThemePreference {
    match t {
        "dark" => egui::ThemePreference::Dark,
        "system" => egui::ThemePreference::System,
        _ => egui::ThemePreference::Light,
    }
}
