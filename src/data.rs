//! Saved state (offices, agents and settings) and the Arcane Index skill catalog.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Msg {
    pub user: bool,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub role: String,
    pub ins: String,
    pub shirt: [u8; 3],
    pub skin: [u8; 3],
    pub hair: u8,
    pub hair_c: [u8; 3],
    pub visor: bool,
    pub office: String,
    pub slot: usize,
    /// Older saves had one hand-off; read once into `handoffs`.
    #[serde(skip_serializing)]
    pub handoff: Option<String>,
    /// Agents this one's finished work flows to (the arrows on the canvas).
    pub handoffs: Vec<String>,
    /// The penguin's hat, eyewear and held item: indexes into scene::HATS, SPECS and ITEMS.
    pub hat: u8,
    pub specs: u8,
    pub item: u8,
    /// Where the node sits on the canvas; None places it by slot.
    pub pos: Option<[f32; 2]>,
    pub web: bool,
    pub skills: Vec<String>,
    pub task: String,
    pub out: String,
    pub out_at: Option<u64>,
    pub demo: bool,
    pub sources: Vec<(String, String)>,
    pub chat: Vec<Msg>,
    pub created: u64,
    /// Provider key from PROVIDERS; empty means Anthropic.
    pub provider: String,
    /// Model id at that provider; empty means the app default.
    pub model: String,
    /// low, medium, high, xhigh or max; empty means the app default.
    pub effort: String,
    /// Managers only: true stops this manager from hiring teammates.
    pub no_hire: bool,
    /// File names of the latest result in the outputs folder.
    pub out_files: Vec<String>,
    /// True stops this agent from looking things up in the second brain.
    pub no_brain: bool,
    /// File format for results (an extension from export.rs); empty means Markdown.
    pub fmt: String,
    /// When the latest task started (seconds), to spot files others changed meanwhile.
    pub started: u64,
    /// Files the latest task created or updated in the project folder, for Undo.
    pub changes: Vec<crate::project::Change>,
}

impl Default for Agent {
    fn default() -> Self {
        Agent {
            id: String::new(),
            name: "Agent".into(),
            kind: "custom".into(),
            role: "Generalist".into(),
            ins: String::new(),
            shirt: SHIRTS[0],
            skin: SKINS[0],
            hair: 0,
            hair_c: HAIRC[0],
            visor: false,
            office: String::new(),
            slot: 0,
            handoff: None,
            handoffs: vec![],
            hat: 0,
            specs: 0,
            item: 0,
            pos: None,
            web: false,
            skills: vec![],
            task: String::new(),
            out: String::new(),
            out_at: None,
            demo: false,
            sources: vec![],
            chat: vec![],
            created: 0,
            provider: String::new(),
            model: String::new(),
            effort: String::new(),
            no_hire: false,
            out_files: vec![],
            no_brain: false,
            fmt: String::new(),
            started: 0,
            changes: vec![],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub api_key: String,
    pub model: String,
    pub effort: String,
    pub skills_dir: String,
    /// API keys for the other providers, by provider key.
    pub keys: BTreeMap<String, String>,
    /// Models each provider reported, by provider key.
    pub models: BTreeMap<String, Vec<String>>,
    /// Ollama's OpenAI-compatible address.
    pub ollama_url: String,
    /// Folder of the connected second brain; empty when none.
    pub brain_dir: String,
    /// The message bar is folded down to a slim strip.
    pub msg_collapsed: bool,
    /// "light", "dark" or "system".
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            api_key: String::new(),
            model: "claude-opus-5-5".into(),
            effort: "medium".into(),
            skills_dir: String::new(),
            keys: BTreeMap::new(),
            models: BTreeMap::new(),
            ollama_url: String::new(),
            brain_dir: String::new(),
            msg_collapsed: false,
            theme: "light".into(),
        }
    }
}

/// Models an agent can run on: id, short name, what it's good for.
pub const MODELS: &[(&str, &str, &str)] = &[
    ("claude-opus-5-5", "Opus 5.5", "best quality"),
    ("claude-sonnet-5-5", "Sonnet 5.5", "faster, lower cost"),
    ("claude-haiku-5-5", "Haiku 5.5", "fastest, lowest cost"),
];

/// Where an agent's model runs. Everything but Anthropic speaks the OpenAI-style chat API.
pub struct Provider {
    pub key: &'static str,
    pub name: &'static str,
    /// Short name for an agent's header.
    pub short: &'static str,
    /// OpenAI-compatible base URL (unused for Anthropic).
    pub base: &'static str,
    /// Environment variable read when no key is saved.
    pub env: &'static str,
    pub key_hint: &'static str,
    /// Command-line tool that signs in with a subscription instead of a key; empty for APIs.
    pub cli: &'static str,
    /// How to install the tool and sign in, shown in Settings.
    pub setup: &'static str,
}

pub const PROVIDERS: &[Provider] = &[
    Provider { key: "anthropic", name: "Anthropic (Claude)", short: "Claude", base: "", env: "ANTHROPIC_API_KEY", key_hint: "sk-ant-...", cli: "", setup: "" },
    Provider { key: "claude-code", name: "Claude (subscription)", short: "Claude Code", base: "", env: "", key_hint: "", cli: "claude",
        setup: "Uses your Claude Pro or Max plan through Claude Code. Install it from claude.com/product/claude-code, then run \"claude\" once in a terminal and sign in." },
    Provider { key: "openai", name: "OpenAI (GPT)", short: "OpenAI", base: "https://api.openai.com/v1", env: "OPENAI_API_KEY", key_hint: "sk-...", cli: "", setup: "" },
    Provider { key: "codex", name: "ChatGPT (subscription)", short: "Codex", base: "", env: "", key_hint: "", cli: "codex",
        setup: "Uses your ChatGPT plan through OpenAI's Codex CLI. Install it with \"npm install -g @openai/codex\", then run \"codex\" once and choose Sign in with ChatGPT." },
    Provider { key: "gemini", name: "Google Gemini", short: "Gemini", base: "https://generativelanguage.googleapis.com/v1beta/openai", env: "GEMINI_API_KEY", key_hint: "AIza...", cli: "", setup: "" },
    Provider { key: "gemini-cli", name: "Gemini (Google account)", short: "Gemini CLI", base: "", env: "", key_hint: "", cli: "gemini",
        setup: "Uses your Google account (free tier or Google AI plan) through Google's Gemini CLI. Install it with \"npm install -g @google/gemini-cli\", then run \"gemini\" once and choose Sign in with Google." },
    Provider { key: "xai", name: "xAI (Grok)", short: "Grok", base: "https://api.x.ai/v1", env: "XAI_API_KEY", key_hint: "xai-...", cli: "", setup: "" },
    Provider { key: "ollama", name: "Ollama (local)", short: "Ollama", base: "http://localhost:11434/v1", env: "", key_hint: "", cli: "", setup: "" },
];

pub fn provider(key: &str) -> &'static Provider {
    PROVIDERS.iter().find(|p| p.key == key).unwrap_or(&PROVIDERS[0])
}

/// Finds a command-line tool on PATH, or where its installer usually puts it.
pub fn find_cli(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let exts: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = dirs::home_dir() {
        dirs.push(h.join(".local").join("bin"));
        dirs.push(h.join(".claude").join("local"));
        dirs.push(h.join(".npm-global").join("bin"));
    }
    if let Some(d) = dirs::config_dir() {
        dirs.push(d.join("npm")); // %APPDATA%\npm on Windows
    }
    dirs.into_iter().flat_map(|d| exts.iter().map(move |e| d.join(format!("{name}{e}")))).find(|p| p.is_file())
}

/// An empty folder the command-line tools run in, so they never touch your projects.
pub fn cli_workdir() -> PathBuf {
    let d = dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("AgentStudio").join("Workspace");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub const EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];

/// Short name for a model id, such as "Opus 5.5".
pub fn model_name(id: &str) -> String {
    MODELS.iter().find(|m| m.0 == id).map(|m| m.1.to_string()).unwrap_or_else(|| id.to_string())
}

/// An office: its own floor, crew and project.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Office {
    pub id: String,
    pub name: String,
    /// What this office is working on; shared with every agent in it.
    pub project: String,
    pub color: usize,
    /// Ids of connected offices: same overall project, different aspects.
    pub links: Vec<String>,
    /// The project folder the office's agents read and update; empty means the Outputs folder.
    pub folder: String,
    /// True once you've been asked to pick a folder and said not now.
    pub folder_asked: bool,
    /// Where the room's frame sits on the canvas when it has no agents placed; None places it by order.
    pub pos: Option<[f32; 2]>,
}

pub const MAX_OFFICES: usize = 4;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Store {
    pub offices: Vec<Office>,
    pub agents: Vec<Agent>,
    pub settings: Settings,
    /// The message bar's history: what you sent and what came back.
    pub messages: Vec<Post>,
    /// Save format: 2 once agents are penguins with hats, eyewear and items.
    pub version: u32,
}

/// One line in the message bar.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Post {
    pub at: u64,
    /// True for messages you sent.
    pub user: bool,
    /// Agent id of the sender; empty for you.
    pub agent: String,
    pub from: String,
    /// Who it went to, such as "All offices" or "HQ".
    pub to: String,
    pub text: String,
    pub err: bool,
}

pub const SHIRTS: [[u8; 3]; 8] = [
    [98, 58, 184],
    [240, 96, 77],
    [13, 148, 136],
    [232, 180, 60],
    [120, 168, 104],
    [176, 132, 220],
    [70, 120, 200],
    [64, 60, 84],
];
pub const SKINS: [[u8; 3]; 5] = [
    [248, 215, 184],
    [234, 180, 138],
    [201, 139, 94],
    [154, 100, 64],
    [107, 67, 41],
];
pub const HAIRC: [[u8; 3]; 6] = [
    [34, 28, 36],
    [107, 62, 31],
    [217, 164, 65],
    [168, 66, 46],
    [120, 84, 190],
    [196, 196, 206],
];

pub struct Kind {
    pub key: &'static str,
    pub role: &'static str,
    pub web: bool,
    pub skills: &'static [&'static str],
    pub ins: &'static str,
}

pub const KINDS: &[Kind] = &[
    Kind { key: "manager", role: "Manager", web: false, skills: &["workflow-loop"],
        ins: "Lead the team. Break the office's project into clear pieces, give each teammate the part that fits their role, and say how the pieces fit together." },
    Kind { key: "researcher", role: "Researcher", web: true, skills: &["autoresearch", "defuddle"],
        ins: "Gather the key facts, figures and open questions on the topic. Be specific, say where you are unsure, and keep notes tidy for a teammate." },
    Kind { key: "writer", role: "Writer", web: false, skills: &["writer"],
        ins: "Turn the material into clear, engaging prose for a general reader, with a strong opening and short paragraphs." },
    Kind { key: "editor", role: "Editor", web: false, skills: &["editor"],
        ins: "Tighten the text, fix errors and unclear phrasing, and return the improved final version followed by a three-bullet change log." },
    Kind { key: "analyst", role: "Analyst", web: false, skills: &["critique", "steelman"],
        ins: "Break the problem down, compare the options with pros and cons, and finish with a clear recommendation and why." },
    Kind { key: "planner", role: "Planner", web: false, skills: &["workflow-loop"],
        ins: "Produce a step-by-step plan with order, rough timing and what could go wrong at each step." },
    Kind { key: "designer", role: "UI designer", web: false, skills: &["emil-design-eng", "apple-design", "animate"],
        ins: "Design and critique interfaces and motion with a high craft bar. Give concrete values: sizes, timings, easing curves." },
    Kind { key: "coder", role: "Coder", web: false, skills: &[],
        ins: "Write clean, commented code that solves the task, then explain briefly how to run it." },
    Kind { key: "custom", role: "Generalist", web: false, skills: &[],
        ins: "Do the task carefully and clearly." },
];

pub fn kind(key: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.key == key).unwrap_or(&KINDS[KINDS.len() - 1])
}

/// The kind that best fits a role title a manager asked for ("Designer" finds "UI designer").
/// Unknown roles get the generalist kind.
pub fn kind_for_role(role: &str) -> &'static Kind {
    let r = role.trim().to_lowercase();
    let hires = || KINDS.iter().filter(|k| k.key != "manager" && k.key != "custom");
    hires()
        .find(|k| k.key == r || k.role.to_lowercase() == r)
        .or_else(|| hires().find(|k| !r.is_empty() && (k.role.to_lowercase().contains(&r) || r.contains(k.key))))
        .unwrap_or(&KINDS[KINDS.len() - 1])
}

/// Splits a manager's reply into the rest of the text and its "HIRE Name: Role" lines.
pub fn parse_hires(text: &str) -> (String, Vec<(String, String)>) {
    let mut rest = vec![];
    let mut out: Vec<(String, String)> = vec![];
    for line in text.lines() {
        let l = line.trim().trim_start_matches(['-', '*', '•']).trim();
        if l.len() > 5 && l.is_char_boundary(5) && l[..5].eq_ignore_ascii_case("hire ") {
            if let Some((who, role)) = l[5..].split_once(':') {
                let who = who.trim().trim_start_matches('@').trim().to_string();
                let role = role.trim().trim_end_matches(['.', ',', ';']).trim().to_string();
                if !who.is_empty() && !role.is_empty() {
                    if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(&who)) {
                        out.push((who, role));
                    }
                    continue;
                }
            }
        }
        rest.push(line);
    }
    (rest.join("\n").trim().to_string(), out)
}

/// Splits a manager's reply into the plan text and its "ASSIGN Name: work" lines.
/// Names are matched case-insensitively against `names`; unknown names are kept in the plan.
pub fn parse_assignments(text: &str, names: &[String]) -> (String, Vec<(String, String)>) {
    let mut plan = vec![];
    let mut out: Vec<(String, String)> = vec![];
    for line in text.lines() {
        let l = line.trim().trim_start_matches(['-', '*', '•']).trim();
        let rest = if l.len() >= 7 && l.is_char_boundary(7) && l[..7].eq_ignore_ascii_case("assign ") {
            Some(l[7..].trim())
        } else {
            l.strip_prefix('@')
        };
        if let Some((who, work)) = rest.and_then(|r| r.split_once(':')) {
            let who = who.trim().trim_start_matches('@').trim();
            if let Some(n) = names.iter().find(|n| n.eq_ignore_ascii_case(who)) {
                if !work.trim().is_empty() {
                    match out.iter_mut().find(|(o, _)| o == n) {
                        Some((_, w)) => {
                            w.push(' ');
                            w.push_str(work.trim());
                        }
                        None => out.push((n.clone(), work.trim().to_string())),
                    }
                    continue;
                }
            }
        }
        plan.push(line);
    }
    (plan.join("\n").trim().to_string(), out)
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn ago(t: u64) -> String {
    let d = now_secs().saturating_sub(t);
    match d {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", d / 60),
        3600..=86399 => format!("{} h ago", d / 3600),
        _ => format!("{} days ago", d / 86400),
    }
}

pub fn data_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AgentStudio")
        .join("state.json")
}

/// A path for display with the user's home folder hidden, so screenshots don't show the
/// account name: `%APPDATA%\...` or `~\...` on Windows, `~/...` elsewhere.
pub fn short_path(p: &Path) -> String {
    let sep = std::path::MAIN_SEPARATOR;
    let tail = |base: &Path, label: &str| -> Option<String> {
        let rest = p.strip_prefix(base).ok()?;
        let r = rest.to_string_lossy();
        Some(if r.is_empty() { label.to_string() } else { format!("{label}{sep}{r}") })
    };
    // the app's own folder shows by its name, e.g. Arcane-Studio\Outputs
    if let Some(h) = app_home() {
        if let Some(s) = h.file_name().map(|n| n.to_string_lossy().to_string()).and_then(|n| tail(&h, &n)) {
            return s;
        }
    }
    if cfg!(windows) {
        if let Some(s) = dirs::data_dir().and_then(|d| tail(&d, "%APPDATA%")) {
            return s;
        }
    }
    if let Some(s) = dirs::home_dir().and_then(|d| tail(&d, "~")) {
        return s;
    }
    p.to_string_lossy().to_string()
}

/// The folder next to the program, or the project folder for a build run from its `target`
/// folder. None when that folder can't be written to (for example under Program Files).
fn portable_home() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut dir = exe.parent()?.to_path_buf();
    // cargo puts builds in <project>/target/[<target>/]release
    if let Some(t) = dir.ancestors().find(|a| a.file_name().map(|n| n == "target").unwrap_or(false)) {
        if let Some(root) = t.parent().filter(|r| r.join("Cargo.toml").is_file()) {
            dir = root.to_path_buf();
        }
    }
    let probe = dir.join(".agent-studio-write-test");
    std::fs::write(&probe, b"").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(dir)
}

/// The folder that holds Skills and Outputs: next to the program, so they're easy to find.
/// `AGENT_STUDIO_HOME` overrides it. Falls back to the per-user folders when the program's
/// folder can't be written to.
pub fn app_home() -> Option<PathBuf> {
    if let Some(h) = std::env::var_os("AGENT_STUDIO_HOME").filter(|h| !h.is_empty()) {
        return Some(PathBuf::from(h));
    }
    static HOME: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    HOME.get_or_init(portable_home).clone()
}

/// The per-user folders used before Skills and Outputs moved next to the program.
fn old_skills_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("AgentStudio").join("Skills")
}

fn old_outputs_dir() -> PathBuf {
    dirs::document_dir()
        .map(|d| d.join("Agent Studio"))
        .or_else(|| dirs::data_dir().map(|d| d.join("AgentStudio")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Outputs")
}

/// Where finished work is saved: the Outputs folder next to the program.
pub fn outputs_dir() -> PathBuf {
    app_home().map(|h| h.join("Outputs")).unwrap_or_else(old_outputs_dir)
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<usize> {
    std::fs::create_dir_all(to)?;
    let mut n = 0;
    for e in std::fs::read_dir(from)?.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            n += copy_tree(&src, &dst)?;
        } else if !dst.exists() {
            std::fs::copy(&src, &dst)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Copies skills and outputs from the old per-user folders the first time the new folders
/// are used. The old folders are left as they were. Returns how many files were copied.
pub fn move_to_app_home() -> usize {
    let mut n = 0;
    for (old, new) in [(old_skills_dir(), skills_dir()), (old_outputs_dir(), outputs_dir())] {
        if old != new && old.is_dir() && !new.exists() {
            n += copy_tree(&old, &new).unwrap_or(0);
        }
    }
    n
}

/// A saved output file.
#[derive(Clone)]
pub struct OutFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified: u64,
}

/// "2026-12-16" (UTC) from Unix seconds, without a date crate.
pub fn stamp(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    // civil-from-days, Howard Hinnant's algorithm
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Keeps a file name safe on Windows: no reserved characters, no trailing dots or spaces.
pub fn safe_name(s: &str, max: usize) -> String {
    let t: String = s
        .chars()
        .map(|c| if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { ' ' } else { c })
        .collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t: String = t.chars().take(max).collect();
    t.trim_end_matches(['.', ' ']).to_string()
}

/// Code blocks fenced with ``` in a reply, as (file name if the fence names one, extension, code).
pub fn code_blocks(text: &str) -> Vec<(Option<String>, &'static str, String)> {
    crate::export::fences(text)
        .into_iter()
        .filter_map(|(info, code)| {
            let name = crate::export::fence_name(&info);
            let lang = info.split_whitespace().next().unwrap_or("");
            let ext = match &name {
                Some(n) => crate::export::ext_for(n.rsplit('.').next().unwrap_or("")),
                None => crate::export::ext_for(lang),
            };
            let keep = if name.is_some() { !code.trim().is_empty() } else { code.trim().len() >= 40 };
            keep.then_some((name, ext, code))
        })
        .collect()
}

/// Saves a finished task in the format picked for it (see export.rs), plus each code block
/// as its own file. A block whose opening line names a file is saved under that name.
pub fn save_output(agent: &str, role: &str, office: &str, task: &str, text: &str, demo: bool, fmt: &str) -> std::io::Result<Vec<PathBuf>> {
    use crate::export;
    let fmt = export::norm(fmt);
    let dir = outputs_dir();
    std::fs::create_dir_all(&dir)?;
    let topic = safe_name(task.lines().next().unwrap_or(""), 40);
    let mut base = format!("{} {}", stamp(now_secs()), safe_name(agent, 24));
    if !topic.is_empty() {
        base.push_str(&format!(" - {topic}"));
    }
    if demo {
        base.push_str(" (demo)");
    }
    let unique = |name: String| -> PathBuf {
        let p = dir.join(&name);
        if !p.exists() {
            return p;
        }
        let (stem, ext) = name.rsplit_once('.').map(|(a, b)| (a.to_string(), format!(".{b}"))).unwrap_or((name.clone(), String::new()));
        (2..).map(|i| dir.join(format!("{stem} ({i}){ext}"))).find(|p| !p.exists()).unwrap()
    };
    let blocks = code_blocks(text);
    // the block the main file is made from, when the format is code (or a whole html page / csv)
    let main_block = blocks.iter().position(|(name, ext, code)| {
        name.is_none()
            && *ext == fmt
            && match fmt {
                "html" => code.to_lowercase().contains("<html") || code.to_lowercase().contains("<!doctype"),
                "csv" => true,
                f => export::is_code(f),
            }
    });
    let main_block = main_block.or_else(|| if export::is_code(fmt) { blocks.iter().position(|b| b.0.is_none()) } else { None });
    let title = if task.trim().is_empty() { format!("{agent}, {role}") } else { task.trim().lines().next().unwrap_or("").to_string() };
    let byline = format!("By {agent}, {role}, in {office}");
    let bytes: Vec<u8> = match main_block {
        Some(i) => {
            let code = &blocks[i].2;
            if fmt == "csv" { format!("\u{feff}{}\n", code.trim_end()).into_bytes() } else { format!("{}\n", code.trim_end()).into_bytes() }
        }
        None if export::is_code(fmt) => format!("{}\n", text.trim_end()).into_bytes(),
        None => {
            let head = if task.trim().is_empty() { String::new() } else { format!("# {}\n\n", task.trim()) };
            match fmt {
                "csv" | "xlsx" => export::render(fmt, &title, text),
                "md" => format!("{head}{byline}\n\n{text}\n").into_bytes(),
                _ => export::render(fmt, &title, &format!("{head}*{byline}*\n\n{text}\n")),
            }
        }
    };
    let mut saved = vec![];
    let p = unique(format!("{base}.{fmt}"));
    std::fs::write(&p, bytes)?;
    saved.push(p);
    for (i, (name, ext, code)) in blocks.into_iter().enumerate() {
        if Some(i) == main_block || (name.is_none() && ext == fmt && !export::is_code(fmt) && fmt != "html") {
            continue;
        }
        let (p, data) = match name {
            Some(n) => {
                let n = safe_file(n.rsplit(['/', '\\']).next().unwrap_or(&n));
                let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
                let data = match ext.as_str() {
                    "docx" | "pdf" | "xlsx" => export::render(&ext, n.rsplit_once('.').map(|x| x.0).unwrap_or(&n), &code),
                    _ => format!("{}\n", code.trim_end()).into_bytes(),
                };
                (unique(format!("{base} - {n}")), data)
            }
            None => (unique(format!("{base} - {}.{ext}", i + 1)), format!("{code}\n").into_bytes()),
        };
        std::fs::write(&p, data)?;
        saved.push(p);
    }
    Ok(saved)
}

/// A file name an agent gave, made safe for the outputs folder.
fn safe_file(n: &str) -> String {
    let n: String = n.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let n = n.trim().trim_matches('.').to_string();
    let n: String = n.chars().take(80).collect();
    if n.is_empty() { "file.txt".into() } else { n }
}

/// Saved outputs, newest first.
pub fn list_outputs() -> Vec<OutFile> {
    let mut v: Vec<OutFile> = std::fs::read_dir(outputs_dir())
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let md = e.metadata().ok()?;
                    md.is_file().then(|| OutFile {
                        path: e.path(),
                        name: e.file_name().to_string_lossy().to_string(),
                        size: md.len(),
                        modified: md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    v
}

/// Opens a file with its default app, or a folder in the file manager.
pub fn open_path(p: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    let mut c = {
        let mut c = std::process::Command::new("explorer");
        c.arg(p);
        c
    };
    #[cfg(target_os = "macos")]
    let mut c = {
        let mut c = std::process::Command::new("open");
        c.arg(p);
        c
    };
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let mut c = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(p);
        c
    };
    c.spawn().map(|_| ())
}

/// Shows a file selected in its folder (Windows, macOS) or opens the folder (elsewhere).
pub fn show_in_folder(p: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        return std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn().map(|_| ());
    }
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("open").arg("-R").arg(p).spawn().map(|_| ());
    }
    #[allow(unreachable_code)]
    open_path(p.parent().unwrap_or(p))
}

/// Copies an output into the Downloads folder. Returns where it went.
pub fn download(p: &Path) -> std::io::Result<PathBuf> {
    let dir = dirs::download_dir().or_else(dirs::desktop_dir).or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from("."));
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "output.txt".into());
    let mut dest = dir.join(&name);
    let mut i = 2;
    while dest.exists() {
        let (stem, ext) = name.rsplit_once('.').map(|(a, b)| (a.to_string(), format!(".{b}"))).unwrap_or((name.clone(), String::new()));
        dest = dir.join(format!("{stem} ({i}){ext}"));
        i += 1;
    }
    std::fs::copy(p, &dest)?;
    Ok(dest)
}

pub fn load() -> Store {
    let mut st: Store = std::fs::read_to_string(data_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    migrate(&mut st);
    st
}

/// Brings older saves up to date.
fn migrate(st: &mut Store) {
    for a in st.agents.iter_mut() {
        if let Some(h) = a.handoff.take() {
            if !a.handoffs.contains(&h) {
                a.handoffs.push(h);
            }
        }
    }
    if st.version < 2 {
        // dress everyone for their role
        for a in st.agents.iter_mut() {
            (a.hat, a.specs, a.item) = outfit(&a.kind);
        }
        st.version = 2;
    }
}

/// The hat, eyewear and item a role starts with.
pub fn outfit(kind: &str) -> (u8, u8, u8) {
    match kind {
        "manager" => (4, 0, 1),
        "researcher" => (0, 1, 5),
        "writer" => (3, 0, 2),
        "editor" => (0, 3, 3),
        "analyst" => (1, 2, 8),
        "planner" => (9, 0, 6),
        "designer" => (10, 0, 7),
        "coder" => (8, 0, 4),
        _ => (2, 0, 1),
    }
}

pub fn save(store: &Store) -> Result<(), String> {
    let p = data_path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

// ---------- skills ----------

#[derive(Clone, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub cat: String,
    pub desc: String,
    /// Full SKILL.md text, present when the skills folder was loaded from disk.
    #[serde(skip)]
    pub body: Option<String>,
}

/// Tests that change where the app keeps its folders, or run programs inside them, take turns.
#[cfg(test)]
pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// ---------------- second brain ----------------

/// A note from the user's second brain (an Obsidian vault or any folder of notes).
pub struct Note {
    pub title: String,
    /// Path inside the brain folder.
    pub rel: String,
    pub text: String,
    /// `text` in ASCII lower case: same byte positions, for searching.
    low: String,
}

pub struct Brain {
    pub root: PathBuf,
    pub notes: Vec<Note>,
}

/// One note picked for a task, with the part of it that matched.
pub struct Hit {
    pub title: String,
    pub path: PathBuf,
    pub snippet: String,
}

const NOTE_EXTS: &[&str] = &["md", "markdown", "txt", "org"];
const MAX_NOTES: usize = 20_000;

fn note_title(text: &str, stem: &str) -> String {
    if let Some(t) = fm_value(text, "title").filter(|t| !t.is_empty()) {
        return t;
    }
    text.lines()
        .find_map(|l| l.strip_prefix("# ").map(|t| t.trim().to_string()))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| stem.to_string())
}

/// Reads every note in a folder. Skips hidden folders (.obsidian, .git, .trash) and big files.
pub fn index_brain(root: &Path) -> Result<Brain, String> {
    if !root.is_dir() {
        return Err(format!("{} isn't a folder.", short_path(root)));
    }
    let mut notes = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            let Ok(md) = e.metadata() else { continue };
            if md.is_dir() {
                stack.push(path);
                continue;
            }
            let ext = path.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !NOTE_EXTS.contains(&ext.as_str()) || md.len() > 2_000_000 {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let rel = path.strip_prefix(root).map(|r| r.to_string_lossy().to_string()).unwrap_or(name);
            let title = note_title(&text, &stem);
            notes.push(Note { low: text.to_ascii_lowercase(), title, rel, text });
            if notes.len() >= MAX_NOTES {
                break;
            }
        }
        if notes.len() >= MAX_NOTES {
            break;
        }
    }
    if notes.is_empty() {
        return Err("No notes found. The folder needs Markdown (.md) or text files.".into());
    }
    notes.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(Brain { root: root.to_path_buf(), notes })
}

const STOP: &[&str] = &[
    "the", "and", "for", "are", "but", "not", "you", "your", "with", "this", "that", "from", "they", "will", "would", "there", "their", "what",
    "about", "which", "when", "make", "like", "into", "than", "then", "them", "these", "some", "could", "other", "more", "also", "how", "all",
    "can", "has", "have", "had", "was", "were", "its", "our", "out", "who", "why", "please", "write", "give", "need", "want", "should", "each",
];

fn terms(q: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for w in q.to_ascii_lowercase().split(|c: char| !c.is_alphanumeric()) {
        if w.len() >= 3 && !STOP.contains(&w) && !v.iter().any(|x| x == w) {
            v.push(w.to_string());
        }
    }
    v.truncate(32);
    v
}

fn floor_char(s: &str, mut i: usize) -> usize {
    i = i.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// The notes that best match a task, each cut to the part that matters, within `budget` chars.
pub fn search_brain(b: &Brain, query: &str, max: usize, budget: usize) -> Vec<Hit> {
    let ts = terms(query);
    if ts.is_empty() {
        return vec![];
    }
    let n = b.notes.len() as f32;
    let idf: Vec<f32> = ts
        .iter()
        .map(|t| {
            let df = b.notes.iter().filter(|x| x.low.contains(t.as_str())).count() as f32;
            if df == 0.0 { 0.0 } else { (n / df).ln() + 1.0 }
        })
        .collect();
    let mut scored: Vec<(f32, usize)> = b
        .notes
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let title = x.title.to_ascii_lowercase();
            let mut sc = 0.0;
            let mut found = 0;
            for (t, w) in ts.iter().zip(&idf) {
                let c = x.low.matches(t.as_str()).take(20).count();
                if c > 0 {
                    found += 1;
                    sc += w * (c as f32).sqrt();
                }
                if title.contains(t.as_str()) {
                    sc += w * 3.0;
                }
            }
            // a note matching several of the words beats one repeating a single word
            (sc > 0.0).then_some((sc * (found as f32).sqrt(), i))
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.truncate(max);
    if scored.is_empty() {
        return vec![];
    }
    let each = (budget / scored.len()).max(600);
    scored
        .into_iter()
        .map(|(_, i)| {
            let x = &b.notes[i];
            let body = x.text.trim();
            let snippet = if body.len() <= each {
                body.to_string()
            } else {
                // start a little before the first match of the rarest word in this note
                let pos = ts
                    .iter()
                    .zip(&idf)
                    .filter_map(|(t, w)| x.low.find(t.as_str()).map(|p| (w, p)))
                    .max_by(|a, b| a.0.total_cmp(b.0))
                    .map(|(_, p)| p)
                    .unwrap_or(0);
                let mut start = floor_char(&x.text, pos.saturating_sub(each / 4));
                if let Some(nl) = x.text[..start].rfind('\n').filter(|nl| start - nl < 200) {
                    start = nl + 1;
                }
                let end = floor_char(&x.text, start + each);
                let pre = if start > 0 { "[...]\n" } else { "" };
                let post = if end < x.text.len() { "\n[...]" } else { "" };
                format!("{pre}{}{post}", x.text[start..end].trim())
            };
            Hit { title: x.title.clone(), path: b.root.join(&x.rel), snippet }
        })
        .collect()
}

/// The user's skill library: one folder per skill, each holding a SKILL.md.
pub fn skills_dir() -> PathBuf {
    app_home().map(|h| h.join("Skills")).unwrap_or_else(old_skills_dir)
}

/// Every skill in the library, sorted by name.
pub fn library() -> Vec<Skill> {
    let mut v: Vec<Skill> = std::fs::read_dir(skills_dir())
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let text = std::fs::read_to_string(e.path().join("SKILL.md")).ok()?;
                    let id = e.file_name().to_string_lossy().to_string();
                    let (name, desc, _) = parse_skill_md(&text);
                    let cat = fm_value(&text, "category").filter(|c| !c.is_empty()).unwrap_or_else(|| "Skills".into());
                    Some(Skill { name: name.filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone()), id, cat, desc: desc.unwrap_or_default(), body: Some(text) })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    v
}

/// A folder-safe id: lowercase letters, digits and dashes.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').chars().take(60).collect()
}

/// Every SKILL.md under a folder, at most 4 levels down.
fn find_skill_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 4 && !e.file_name().to_string_lossy().starts_with('.') {
                find_skill_files(&p, depth + 1, out);
            }
        } else if e.file_name().to_string_lossy().eq_ignore_ascii_case("SKILL.md") {
            out.push(p);
        }
    }
}

/// Copies skills into the library. Takes SKILL.md files, other .md files (one skill each),
/// or folders (every SKILL.md inside). Returns the names added and any problems.
pub fn import_skills(paths: &[PathBuf]) -> (Vec<String>, Vec<String>) {
    let mut files: Vec<PathBuf> = vec![];
    let mut problems = vec![];
    for p in paths {
        let shown = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if p.is_dir() {
            let before = files.len();
            find_skill_files(p, 0, &mut files);
            if files.len() == before {
                problems.push(format!("No SKILL.md found in {shown}"));
            }
        } else if p.extension().map(|e| e.eq_ignore_ascii_case("md")).unwrap_or(false) {
            files.push(p.clone());
        } else {
            problems.push(format!("{shown} isn't a skill: drop a SKILL.md, a .md file or a folder"));
        }
    }
    let mut added = vec![];
    for f in files {
        let text = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("Couldn't read {}: {e}", f.display()));
                continue;
            }
        };
        let (name, _, _) = parse_skill_md(&text);
        let is_skill_md = f.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("SKILL.md")).unwrap_or(false);
        let fallback = if is_skill_md { f.parent().and_then(|d| d.file_name()) } else { f.file_stem() }.map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let id = slug(name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&fallback));
        if id.is_empty() {
            problems.push(format!("Couldn't name the skill in {}", f.display()));
            continue;
        }
        let dir = skills_dir().join(&id);
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("SKILL.md"), &text)) {
            problems.push(format!("Couldn't save {id}: {e}"));
            continue;
        }
        added.push(name.unwrap_or(id));
    }
    (added, problems)
}

/// Deletes a skill from the library.
pub fn remove_skill(id: &str) -> std::io::Result<()> {
    if id.is_empty() || id.contains(['/', '\\', '.']) {
        return Ok(());
    }
    std::fs::remove_dir_all(skills_dir().join(id))
}

/// One `key: value` line from a file's frontmatter.
fn fm_value(text: &str, key: &str) -> Option<String> {
    let t = text.replace("\r\n", "\n");
    let fm = t.strip_prefix("---")?.split("\n---").next()?.to_string();
    fm.lines().find_map(|l| l.strip_prefix(&format!("{key}:")).map(strip_quotes))
}

fn strip_quotes(s: &str) -> String {
    s.trim().trim_matches('"').trim_matches('\'').to_string()
}

/// Parses `name:` and `description:` from YAML-ish frontmatter, and returns the body after it.
fn parse_skill_md(text: &str) -> (Option<String>, Option<String>, String) {
    let t = text.replace("\r\n", "\n");
    if !t.starts_with("---") {
        return (None, None, t);
    }
    let rest = &t[3..];
    let Some(end) = rest.find("\n---") else { return (None, None, t) };
    let fm = &rest[..end];
    let body = rest[end + 4..].trim_start_matches(|c| c == '-' || c == '\n').to_string();
    let (mut name, mut desc) = (None, None);
    let lines: Vec<&str> = fm.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if let Some(v) = l.strip_prefix("name:") {
            name = Some(strip_quotes(v));
        } else if let Some(v) = l.strip_prefix("description:") {
            let v = v.trim();
            if v.is_empty() || v.starts_with('>') || v.starts_with('|') {
                let mut parts = vec![];
                while i + 1 < lines.len() && (lines[i + 1].starts_with(' ') || lines[i + 1].starts_with('\t')) {
                    i += 1;
                    parts.push(lines[i].trim());
                }
                desc = Some(parts.join(" "));
            } else {
                desc = Some(strip_quotes(v));
            }
        }
        i += 1;
    }
    let desc = desc.map(|d| d.split("Triggers on:").next().unwrap_or("").trim().to_string());
    (name, desc, body)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_old_hand_offs() {
        let json = r#"{"agents":[{"id":"a","name":"Ada","kind":"researcher","handoff":"b"},{"id":"b","name":"Milo"}]}"#;
        let mut st: super::Store = serde_json::from_str(json).unwrap();
        super::migrate(&mut st);
        assert_eq!(st.agents[0].handoffs, vec!["b".to_string()]);
        assert!(st.agents[0].handoff.is_none());
        // dressed for their role, and the old field isn't written back
        assert_eq!(st.version, 2);
        assert_eq!((st.agents[0].hat, st.agents[0].specs, st.agents[0].item), super::outfit("researcher"));
        let out = serde_json::to_string(&st).unwrap();
        assert!(!out.contains("\"handoff\""));
        assert!(out.contains("\"handoffs\":[\"b\"]"));
    }

    use super::*;
    #[test]
    fn output_helpers() {
        assert_eq!(stamp(0), "1970-01-01");
        assert_eq!(stamp(1_797_420_205), "2026-12-16");
        assert_eq!(stamp(951_782_400), "2000-02-29");
        assert_eq!(safe_name("a/b: c?.", 40), "a b c");
        let t = "Here:\n```html\n<!doctype html><html><body>Hello there, world!</body></html>\n```\nand ```py\nx\n```";
        let b = code_blocks(t);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].1, "html");
    }

    #[test]
    fn parses_hires() {
        let t = "Plan here.\nHIRE Sam: UI designer.\n- hire Ivy: Copywriter\nASSIGN Sam: Mock up the page.";
        let (rest, h) = parse_hires(t);
        assert_eq!(h, vec![("Sam".to_string(), "UI designer".to_string()), ("Ivy".to_string(), "Copywriter".to_string())]);
        assert_eq!(rest, "Plan here.\nASSIGN Sam: Mock up the page.");
        assert_eq!(kind_for_role("Designer").key, "designer");
        assert_eq!(kind_for_role("coder").key, "coder");
        assert_eq!(kind_for_role("Copywriter").key, "writer");
        assert_eq!(kind_for_role("Accountant").key, "custom");
    }

    #[test]
    fn hides_home_folder() {
        let home = dirs::home_dir().unwrap();
        let p = home.join("Arcane-Index").join("skills");
        let short = short_path(&p);
        assert!(!short.contains(&*home.to_string_lossy()), "{short}");
    }

    #[test]
    fn parses_folded_description() {
        let t = "---\nname: critique\ndescription: >\n  Finds flaws.\n  Triggers on: x\n---\n# Body\nText";
        let (n, d, b) = parse_skill_md(t);
        assert_eq!(n.as_deref(), Some("critique"));
        assert_eq!(d.as_deref(), Some("Finds flaws."));
        assert!(b.starts_with("# Body"));
    }
    #[test]
    fn parses_assignments() {
        let names = vec!["Ada".to_string(), "Milo".to_string()];
        let txt = "Plan: do the thing.\n\nASSIGN Ada: research cafes\n- assign milo: write it up\n@Ada: and check prices\nASSIGN Zed: nobody";
        let (plan, a) = parse_assignments(txt, &names);
        assert_eq!(a, vec![("Ada".to_string(), "research cafes and check prices".to_string()), ("Milo".to_string(), "write it up".to_string())]);
        assert!(plan.starts_with("Plan: do the thing."));
        assert!(plan.contains("ASSIGN Zed"));
    }

    #[test]
    fn imports_skills() {
        let _guard = crate::data::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("as-test-{}", now_secs()));
        let src = tmp.join("src");
        std::fs::create_dir_all(src.join("pack").join("critique")).unwrap();
        std::fs::write(src.join("pack").join("critique").join("SKILL.md"), "---\nname: critique\ndescription: Finds flaws.\ncategory: Thinking\n---\nBody").unwrap();
        std::fs::write(src.join("tone.md"), "Write warmly.").unwrap();
        std::fs::write(src.join("photo.png"), "x").unwrap();
        std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
        std::env::set_var("AGENT_STUDIO_HOME", tmp.join("home"));
        let (added, problems) = import_skills(&[src.join("pack"), src.join("tone.md"), src.join("photo.png")]);
        assert_eq!(added, vec!["critique".to_string(), "tone".to_string()]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        if cfg!(target_os = "linux") {
            let lib = library();
            assert_eq!(lib.len(), 2);
            assert_eq!(lib[0].cat, "Thinking");
            assert_eq!(lib[0].desc, "Finds flaws.");
            remove_skill("tone").unwrap();
            assert_eq!(library().len(), 1);
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn searches_the_second_brain() {
        let tmp = std::env::temp_dir().join(format!("as-brain-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("Projects")).unwrap();
        std::fs::create_dir_all(tmp.join(".obsidian")).unwrap();
        std::fs::write(tmp.join(".obsidian").join("app.md"), "pricing pricing pricing").unwrap();
        std::fs::write(tmp.join("Projects").join("cafe.md"), "---\ntitle: Cafe plan\n---\nOur cafe pricing: flat white 4.50, oat milk free.").unwrap();
        let long = format!("# Supplier notes\n{}\nBeans come from Kenya; pricing is per kilo.\n{}", "filler line\n".repeat(400), "more filler\n".repeat(400));
        std::fs::write(tmp.join("suppliers.md"), long).unwrap();
        std::fs::write(tmp.join("diary.txt"), "Went for a walk.").unwrap();
        std::fs::write(tmp.join("photo.png"), "x").unwrap();
        let b = index_brain(&tmp).unwrap();
        assert_eq!(b.notes.len(), 3, "hidden folders and images are skipped");
        let hits = search_brain(&b, "Set the cafe pricing for the menu", 5, 4000);
        assert_eq!(hits[0].title, "Cafe plan");
        assert!(hits.iter().any(|h| h.title == "Supplier notes"));
        assert!(!hits.iter().any(|h| h.title == "diary"));
        let sup = hits.iter().find(|h| h.title == "Supplier notes").unwrap();
        assert!(sup.snippet.contains("Kenya") && sup.snippet.starts_with("[...]") && sup.snippet.len() < 2500, "{}", sup.snippet.len());
        assert!(search_brain(&b, "the and for", 5, 4000).is_empty());
        assert!(index_brain(&tmp.join("nope")).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn slugs_and_frontmatter() {
        assert_eq!(slug("UI Designer: Pro!"), "ui-designer-pro");
        assert_eq!(fm_value("---\nname: x\ncategory: Writing\n---\nbody", "category").as_deref(), Some("Writing"));
        assert_eq!(fm_value("no frontmatter", "category"), None);
    }
}
