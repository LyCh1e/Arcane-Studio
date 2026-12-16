//! Saved state (offices, agents and settings) and the Arcane Index skill catalog.

use serde::{Deserialize, Serialize};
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
    pub handoff: Option<String>,
    pub web: bool,
    pub skills: Vec<String>,
    pub task: String,
    pub out: String,
    pub out_at: Option<u64>,
    pub demo: bool,
    pub sources: Vec<(String, String)>,
    pub chat: Vec<Msg>,
    pub created: u64,
    /// Claude model id; empty means the app default.
    pub model: String,
    /// low, medium, high, xhigh or max; empty means the app default.
    pub effort: String,
    /// Managers only: true stops this manager from hiring teammates.
    pub no_hire: bool,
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
            web: false,
            skills: vec![],
            task: String::new(),
            out: String::new(),
            out_at: None,
            demo: false,
            sources: vec![],
            chat: vec![],
            created: 0,
            model: String::new(),
            effort: String::new(),
            no_hire: false,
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
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            api_key: String::new(),
            model: "claude-opus-5-5".into(),
            effort: "medium".into(),
            skills_dir: String::new(),
        }
    }
}

/// Models an agent can run on: id, short name, what it's good for.
pub const MODELS: &[(&str, &str, &str)] = &[
    ("claude-opus-5-5", "Opus 5.5", "best quality"),
    ("claude-sonnet-5-5", "Sonnet 5.5", "faster, lower cost"),
    ("claude-haiku-5-5", "Haiku 5.5", "fastest, lowest cost"),
];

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
}

pub const MAX_OFFICES: usize = 4;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Store {
    pub offices: Vec<Office>,
    pub agents: Vec<Agent>,
    pub settings: Settings,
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
pub const HAIRS: [&str; 6] = ["Short", "Bun", "Curly", "Long", "Mohawk", "Shaved"];

#[derive(Clone, Copy, PartialEq)]
pub enum Spot {
    Desk,
    Library,
    Whiteboard,
    Meeting,
}

pub struct Kind {
    pub key: &'static str,
    pub role: &'static str,
    pub spot: Spot,
    pub web: bool,
    pub skills: &'static [&'static str],
    pub ins: &'static str,
}

pub const KINDS: &[Kind] = &[
    Kind { key: "manager", role: "Manager", spot: Spot::Meeting, web: false, skills: &["workflow-loop"],
        ins: "Lead the team. Break the office's project into clear pieces, give each teammate the part that fits their role, and say how the pieces fit together." },
    Kind { key: "researcher", role: "Researcher", spot: Spot::Library, web: true, skills: &["autoresearch", "defuddle"],
        ins: "Gather the key facts, figures and open questions on the topic. Be specific, say where you are unsure, and keep notes tidy for a teammate." },
    Kind { key: "writer", role: "Writer", spot: Spot::Desk, web: false, skills: &["writer"],
        ins: "Turn the material into clear, engaging prose for a general reader, with a strong opening and short paragraphs." },
    Kind { key: "editor", role: "Editor", spot: Spot::Desk, web: false, skills: &["editor"],
        ins: "Tighten the text, fix errors and unclear phrasing, and return the improved final version followed by a three-bullet change log." },
    Kind { key: "analyst", role: "Analyst", spot: Spot::Whiteboard, web: false, skills: &["critique", "steelman"],
        ins: "Break the problem down, compare the options with pros and cons, and finish with a clear recommendation and why." },
    Kind { key: "planner", role: "Planner", spot: Spot::Whiteboard, web: false, skills: &["workflow-loop"],
        ins: "Produce a step-by-step plan with order, rough timing and what could go wrong at each step." },
    Kind { key: "designer", role: "UI designer", spot: Spot::Whiteboard, web: false, skills: &["emil-design-eng", "apple-design", "animate"],
        ins: "Design and critique interfaces and motion with a high craft bar. Give concrete values: sizes, timings, easing curves." },
    Kind { key: "coder", role: "Coder", spot: Spot::Desk, web: false, skills: &[],
        ins: "Write clean, commented code that solves the task, then explain briefly how to run it." },
    Kind { key: "custom", role: "Generalist", spot: Spot::Desk, web: false, skills: &[],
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

/// Turns a `~` or `%APPDATA%` prefix back into the real folder.
pub fn expand_path(s: &str) -> PathBuf {
    let s = s.trim();
    let split = |prefix: &str| -> Option<&str> {
        let rest = s.strip_prefix(prefix)?;
        if rest.is_empty() || rest.starts_with('/') || rest.starts_with('\\') {
            Some(rest.trim_start_matches(['/', '\\']))
        } else {
            None
        }
    };
    if let (Some(rest), Some(d)) = (split("%APPDATA%"), dirs::data_dir()) {
        return if rest.is_empty() { d } else { d.join(rest) };
    }
    if let (Some(rest), Some(h)) = (split("~"), dirs::home_dir()) {
        return if rest.is_empty() { h } else { h.join(rest) };
    }
    PathBuf::from(s)
}

pub fn load() -> Store {
    std::fs::read_to_string(data_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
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

pub fn builtin_skills() -> Vec<Skill> {
    serde_json::from_str(include_str!("../assets/skills.json")).unwrap_or_default()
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

/// Loads every `<dir>/<skill>/SKILL.md`. Known skills gain their full text; new ones are added.
pub fn load_dir(dir: &str, skills: &mut Vec<Skill>) -> Result<usize, String> {
    let path = expand_path(dir);
    let shown = short_path(&path);
    let rd = std::fs::read_dir(&path).map_err(|e| format!("Can't open {shown}: {e}"))?;
    let mut n = 0;
    for e in rd.flatten() {
        let f = e.path().join("SKILL.md");
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let id = e.file_name().to_string_lossy().to_string();
        let (name, desc, _) = parse_skill_md(&text);
        n += 1;
        if let Some(s) = skills.iter_mut().find(|s| s.id == id) {
            if let Some(d) = desc.filter(|d| !d.is_empty()) {
                s.desc = d;
            }
            s.body = Some(text);
        } else {
            skills.push(Skill {
                name: name.unwrap_or_else(|| id.clone()),
                id,
                cat: "Local".into(),
                desc: desc.unwrap_or_default(),
                body: Some(text),
            });
        }
    }
    if n == 0 {
        return Err(format!("No SKILL.md files found under {shown}"));
    }
    Ok(n)
}

/// Common places a clone of Arcane-Index might live.
pub fn guess_dir() -> Option<String> {
    let mut c: Vec<PathBuf> = vec![];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            c.push(d.join("Arcane-Index").join("skills"));
            c.push(d.join("..").join("Arcane-Index").join("skills"));
        }
    }
    for base in [dirs::home_dir(), dirs::document_dir(), dirs::desktop_dir()].into_iter().flatten() {
        c.push(base.join("Arcane-Index").join("skills"));
        c.push(base.join("GitHub").join("Arcane-Index").join("skills"));
        c.push(base.join("Obsidian").join("Arcane-Index").join("skills"));
    }
    c.into_iter()
        .find(|p| p.is_dir())
        .map(|p| short_path(&p))
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(expand_path(&short), p);
        assert_eq!(expand_path("/opt/x"), PathBuf::from("/opt/x"));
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
    fn builtin_catalog_loads() {
        assert!(builtin_skills().len() >= 50);
    }
}
