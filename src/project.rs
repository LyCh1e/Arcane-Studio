//! An office's project folder: the files its agents read and update together.
//!
//! Agents get a list of the folder's files and the text of the ones that matter most for the
//! task. They hand back whole files in fenced blocks named with a path; the app writes them,
//! keeping the previous version in `.agentstudio/history` so a change can be undone.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The app's own folder inside a project: history and Markdown sources of Office files.
pub const META: &str = ".agentstudio";
const HISTORY_KEEP: usize = 10;
const SKIP_DIRS: &[&str] = &["node_modules", "target", "__pycache__", "venv", ".venv", "dist", "build", "bin", "obj"];

/// One file a run created or updated.
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Change {
    /// Path relative to the project folder, with forward slashes.
    pub rel: String,
    /// Copy of the file as it was before; empty when the run created it.
    pub backup: String,
    /// True when someone else changed the file during the run, so this version was saved
    /// next to it instead of over it.
    pub conflict: bool,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub rel: String,
    pub size: u64,
    pub modified: u64,
}

fn secs(t: std::io::Result<std::time::SystemTime>) -> u64 {
    t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

/// A path an agent gave, made safe: relative, inside the folder, no `..`, no app or git
/// folders, and names Windows accepts. None when it can't be made safe.
pub fn safe_rel(p: &str) -> Option<String> {
    let p = p.trim().trim_matches(|c| c == '"' || c == '\'' || c == '`').replace('\\', "/");
    let p = p.trim_start_matches("./");
    if p.starts_with('/') || p.contains(':') || p.is_empty() {
        return None;
    }
    let mut parts = vec![];
    for c in p.split('/') {
        let c = c.trim();
        if c.is_empty() || c == "." {
            continue;
        }
        if c == ".." || c.eq_ignore_ascii_case(META) || c.eq_ignore_ascii_case(".git") {
            return None;
        }
        let mut c: String = c.chars().map(|ch| if ch.is_control() || "<>\"|?*".contains(ch) { '_' } else { ch }).collect();
        c = c.trim_end_matches(['.', ' ']).to_string();
        if c.is_empty() {
            return None;
        }
        let stem = c.split('.').next().unwrap_or("").to_uppercase();
        let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
        if reserved {
            c.insert(0, '_');
        }
        parts.push(c.chars().take(120).collect::<String>());
    }
    if parts.is_empty() || parts.len() > 12 {
        return None;
    }
    Some(parts.join("/"))
}

/// Files in the project, newest first (hidden folders and build folders skipped).
pub fn list(root: &Path, max: usize) -> Vec<Entry> {
    let mut out = vec![];
    let mut stack = vec![(root.to_path_buf(), String::new(), 0)];
    while let Some((dir, prefix, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name.starts_with("~$") {
                continue;
            }
            let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
            let Ok(md) = e.metadata() else { continue };
            if md.is_dir() {
                if depth < 8 && !SKIP_DIRS.contains(&name.as_str()) {
                    stack.push((e.path(), rel, depth + 1));
                }
            } else if md.is_file() {
                out.push(Entry { rel, size: md.len(), modified: secs(md.modified()) });
                if out.len() >= max {
                    break;
                }
            }
        }
        if out.len() >= max {
            break;
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.rel.cmp(&b.rel)));
    out
}

fn is_office(rel: &str) -> bool {
    let l = rel.to_lowercase();
    l.ends_with(".docx") || l.ends_with(".pdf") || l.ends_with(".xlsx")
}

fn source_path(root: &Path, rel: &str) -> PathBuf {
    root.join(META).join("sources").join(format!("{rel}.md"))
}

/// The text an agent works from: the file itself, or for Word, PDF and Excel files the
/// Markdown they were made from. The flag says the file changed after that source was saved.
pub fn read_text(root: &Path, rel: &str) -> Option<(String, bool)> {
    let p = root.join(rel);
    if is_office(rel) {
        let src = source_path(root, rel);
        let t = std::fs::read_to_string(&src).ok()?;
        let stale = secs(std::fs::metadata(&p).and_then(|m| m.modified())) > secs(std::fs::metadata(&src).and_then(|m| m.modified())) + 2;
        return Some((t, stale));
    }
    let md = std::fs::metadata(&p).ok()?;
    if md.len() > 400_000 {
        return None;
    }
    let b = std::fs::read(&p).ok()?;
    if b.iter().take(8000).any(|c| *c == 0) {
        return None;
    }
    String::from_utf8(b).ok().map(|t| (t, false))
}

/// What the agents are told about the folder: the file list, then the text of the files
/// that matter most (named in the task, written last time, then the newest), within budget.
pub fn context(root: &Path, task: &str, prefer: &[String], budget: usize) -> String {
    let files = list(root, 3000);
    let mut s = String::new();
    if files.is_empty() {
        s.push_str("The project folder is empty so far.\n");
        return s;
    }
    s.push_str(&format!("Files in the project folder ({}{}):\n", files.len(), if files.len() >= 3000 { "+" } else { "" }));
    let mut shown: Vec<&Entry> = files.iter().take(300).collect();
    shown.sort_by(|a, b| a.rel.cmp(&b.rel));
    for f in &shown {
        s.push_str(&format!("- {} ({})\n", f.rel, size_label(f.size)));
    }
    if files.len() > 300 {
        s.push_str(&format!("- ...and {} more\n", files.len() - 300));
    }
    let t = task.to_lowercase();
    let score = |e: &Entry| -> i32 {
        let rel = e.rel.to_lowercase();
        let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
        let stem = name.rsplit_once('.').map(|x| x.0.to_string()).unwrap_or(name.clone());
        let mut sc = 0;
        if t.contains(&rel) || t.contains(&name) {
            sc += 100;
        } else if stem.len() >= 4 && t.contains(&stem) {
            sc += 40;
        }
        if prefer.iter().any(|p| p.eq_ignore_ascii_case(&e.rel)) {
            sc += 60;
        }
        sc
    };
    let mut order: Vec<&Entry> = files.iter().collect();
    order.sort_by(|a, b| score(b).cmp(&score(a)).then(b.modified.cmp(&a.modified)));
    let mut used = 0;
    let mut bodies = String::new();
    let mut skipped = 0;
    for e in order {
        if used >= budget {
            skipped += 1;
            continue;
        }
        let Some((text, stale)) = read_text(root, &e.rel) else { continue };
        let room = (budget - used).min(16_000);
        let n = text.chars().count();
        let body: String = text.chars().take(room).collect();
        let cut = if n > room { format!("\n[... {} more characters not shown]", n - room) } else { String::new() };
        let note = if is_office(&e.rel) {
            if stale {
                " note=\"Markdown this file was made from; someone edited the file after that, so it may be out of date\""
            } else {
                " note=\"Markdown this file was made from\""
            }
        } else {
            ""
        };
        bodies.push_str(&format!("\n<file path=\"{}\"{note}>\n{body}{cut}\n</file>\n", e.rel));
        used += body.len();
    }
    if !bodies.is_empty() {
        s.push_str("\nCurrent contents:\n");
        s.push_str(&bodies);
    }
    if skipped > 0 {
        s.push_str(&format!("\n({skipped} more files aren't shown here to keep this short.)\n"));
    }
    s
}

pub fn size_label(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / 1024.0 / 1024.0)
    }
}

/// One file to write: path in the project, bytes, and the Markdown source for Office files.
pub struct Out {
    pub rel: String,
    pub bytes: Vec<u8>,
    pub source: Option<String>,
}

fn sibling(rel: &str, tag: &str) -> String {
    let (dir, name) = rel.rsplit_once('/').map(|(d, n)| (format!("{d}/"), n.to_string())).unwrap_or((String::new(), rel.to_string()));
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{dir}{stem} ({tag}).{ext}"),
        _ => format!("{dir}{name} ({tag})"),
    }
}

/// Writes files into the project. An existing file is copied to the history first; one that
/// changed after `since` (someone else edited it during the run) is left alone and this
/// version is saved next to it as "name (who's version).ext".
pub fn apply(root: &Path, files: Vec<Out>, since: u64, who: &str) -> Result<Vec<Change>, String> {
    let mut out: Vec<Change> = vec![];
    let now = crate::data::now_secs();
    for f in files {
        let mut rel = f.rel.clone();
        let mut conflict = false;
        let p = root.join(&rel);
        if p.is_dir() {
            return Err(format!("{rel} is a folder"));
        }
        // a later block for the same path replaces the earlier one in this run
        if let Some(i) = out.iter().position(|c| c.rel == rel) {
            let prev = out.remove(i);
            std::fs::write(root.join(&rel), &f.bytes).map_err(|e| format!("Couldn't write {rel}: {e}"))?;
            if let Some(src) = &f.source {
                write_source(root, &rel, src);
            }
            out.push(prev);
            continue;
        }
        let mut backup = String::new();
        if p.exists() {
            let changed = secs(std::fs::metadata(&p).and_then(|m| m.modified()));
            if changed > since && since > 0 {
                conflict = true;
                let tag = format!("{who}'s version");
                rel = sibling(&rel, &tag);
                let mut i = 2;
                while root.join(&rel).exists() {
                    rel = sibling(&f.rel, &format!("{tag} {i}"));
                    i += 1;
                }
            } else {
                let hist = root.join(META).join("history").join(f.rel.replace('/', "__"));
                std::fs::create_dir_all(&hist).map_err(|e| format!("Couldn't keep a copy of {rel}: {e}"))?;
                let ext = rel.rsplit_once('.').map(|x| format!(".{}", x.1)).unwrap_or_default();
                let mut b = hist.join(format!("{}-{now}{ext}", crate::data::stamp(now)));
                let mut i = 2;
                while b.exists() {
                    b = hist.join(format!("{}-{now}-{i}{ext}", crate::data::stamp(now)));
                    i += 1;
                }
                std::fs::copy(&p, &b).map_err(|e| format!("Couldn't keep a copy of {rel}: {e}"))?;
                if is_office(&rel) {
                    let src = source_path(root, &rel);
                    if src.exists() {
                        let _ = std::fs::copy(&src, PathBuf::from(format!("{}.md", b.display())));
                    }
                }
                prune(&hist);
                backup = b.to_string_lossy().to_string();
            }
        }
        let target = root.join(&rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Couldn't make the folder for {rel}: {e}"))?;
        }
        std::fs::write(&target, &f.bytes).map_err(|e| format!("Couldn't write {rel}: {e}"))?;
        if let Some(src) = &f.source {
            write_source(root, &rel, src);
        }
        out.push(Change { rel, backup, conflict });
    }
    Ok(out)
}

fn write_source(root: &Path, rel: &str, src: &str) {
    let p = source_path(root, rel);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, src);
}

fn prune(hist: &Path) {
    let Ok(rd) = std::fs::read_dir(hist) else { return };
    // copies, without the .md sources kept beside Word, PDF and Excel copies
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let n = p.to_string_lossy().to_lowercase();
            !(n.ends_with(".docx.md") || n.ends_with(".pdf.md") || n.ends_with(".xlsx.md"))
        })
        .collect();
    v.sort();
    while v.len() > HISTORY_KEEP {
        let p = v.remove(0);
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(PathBuf::from(format!("{}.md", p.display())));
    }
}

/// Puts back what a run changed: restores the copies and removes files it created.
pub fn undo(root: &Path, changes: &[Change]) -> Result<usize, String> {
    let mut n = 0;
    for c in changes {
        let p = root.join(&c.rel);
        if c.backup.is_empty() {
            if p.exists() {
                std::fs::remove_file(&p).map_err(|e| format!("Couldn't remove {}: {e}", c.rel))?;
                let _ = std::fs::remove_file(source_path(root, &c.rel));
                n += 1;
            }
        } else {
            std::fs::copy(&c.backup, &p).map_err(|e| format!("Couldn't restore {}: {e}", c.rel))?;
            let src = PathBuf::from(format!("{}.md", c.backup));
            if src.exists() {
                let _ = std::fs::copy(&src, source_path(root, &c.rel));
            }
            n += 1;
        }
    }
    Ok(n)
}

/// The files to write for a finished task. Blocks named with a path become those files; a
/// reply without any is saved whole as "<task>.<format>" so running the same task again
/// updates the same file.
pub fn files_for(task: &str, agent: &str, text: &str, fmt: &str, whole: bool) -> Vec<Out> {
    use crate::export;
    let fmt = export::norm(fmt);
    let mut out = vec![];
    for (info, code) in export::fences(text) {
        let Some(name) = export::fence_name(&info) else { continue };
        let Some(rel) = safe_rel(&name) else { continue };
        if code.trim().is_empty() {
            continue;
        }
        let ext = rel.rsplit('.').next().unwrap_or("").to_lowercase();
        let title = rel.rsplit('/').next().unwrap_or(&rel).rsplit_once('.').map(|x| x.0.to_string()).unwrap_or(rel.clone());
        let (bytes, source) = match ext.as_str() {
            "docx" | "pdf" | "xlsx" => (export::render(&ext, &title, &code), Some(code.clone())),
            "csv" if code.contains('|') && !code.contains(',') => (export::render("csv", &title, &code), None),
            _ => (format!("{}\n", code.trim_end()).into_bytes(), None),
        };
        out.push(Out { rel, bytes, source });
    }
    if !out.is_empty() {
        return out;
    }
    if text.trim().is_empty() || !whole {
        return out;
    }
    let first = task.trim().lines().next().unwrap_or("");
    let mut stem = crate::data::safe_name(first, 60);
    if stem.is_empty() {
        stem = format!("{} notes", crate::data::safe_name(agent, 24));
    }
    let rel = format!("{stem}.{fmt}");
    let blocks = crate::data::code_blocks(text);
    let main = blocks.iter().find(|(n, e, c)| {
        n.is_none()
            && *e == fmt
            && match fmt {
                "html" => c.to_lowercase().contains("<html") || c.to_lowercase().contains("<!doctype"),
                "csv" => true,
                f => export::is_code(f),
            }
    });
    let main = main.or_else(|| if export::is_code(fmt) { blocks.iter().find(|b| b.0.is_none()) } else { None });
    let md = if text.trim_start().starts_with('#') || first.is_empty() { text.trim().to_string() } else { format!("# {}\n\n{}", first.trim(), text.trim()) };
    let (bytes, source) = match main {
        Some((_, _, code)) if fmt == "csv" => (format!("\u{feff}{}\n", code.trim_end()).into_bytes(), None),
        Some((_, _, code)) => (format!("{}\n", code.trim_end()).into_bytes(), None),
        None if export::is_code(fmt) => (format!("{}\n", text.trim_end()).into_bytes(), None),
        None => match fmt {
            "md" => (format!("{md}\n").into_bytes(), None),
            "csv" => (export::render(fmt, &stem, text), None),
            "xlsx" => (export::render(fmt, &stem, text), Some(text.to_string())),
            "docx" | "pdf" => (export::render(fmt, &stem, &md), Some(md.clone())),
            _ => (export::render(fmt, &stem, &md), None),
        },
    };
    out.push(Out { rel, bytes, source });
    out
}

/// Makes "<parent>/<name>", adding " 2", " 3" and so on if that's taken.
pub fn create(parent: &Path, name: &str) -> std::io::Result<PathBuf> {
    let base = crate::data::safe_name(name, 50);
    let base = if base.is_empty() { "Agent Studio project".to_string() } else { base };
    let mut p = parent.join(&base);
    let mut i = 2;
    while p.exists() {
        p = parent.join(format!("{base} {i}"));
        i += 1;
    }
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_paths_inside() {
        assert_eq!(safe_rel("docs/plan.docx").as_deref(), Some("docs/plan.docx"));
        assert_eq!(safe_rel(".\\src\\app.py").as_deref(), Some("src/app.py"));
        assert_eq!(safe_rel("../secret.txt"), None);
        assert_eq!(safe_rel("/etc/passwd"), None);
        assert_eq!(safe_rel("C:/Windows/x.txt"), None);
        assert_eq!(safe_rel(".agentstudio/history/x"), None);
        assert_eq!(safe_rel(".git/config"), None);
        assert_eq!(safe_rel("con.txt").as_deref(), Some("_con.txt"));
        assert_eq!(safe_rel("what?.md").as_deref(), Some("what_.md"));
    }

    #[test]
    fn edits_the_same_file_and_undoes() {
        let root = std::env::temp_dir().join(format!("as-proj-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let reply = "Done.\n\n```menu.md\n# Menu\nLatte 4.50\n```\n\n```docs/plan.docx\n# Plan\n- open in March\n```";
        let c1 = apply(&root, files_for("Write the menu", "Ada", reply, "md", true), 0, "Ada").unwrap();
        assert_eq!(c1.iter().map(|c| c.rel.as_str()).collect::<Vec<_>>(), vec!["menu.md", "docs/plan.docx"]);
        assert!(c1.iter().all(|c| c.backup.is_empty() && !c.conflict));
        assert_eq!(read_text(&root, "docs/plan.docx").unwrap().0, "# Plan\n- open in March");
        // the agent sees the files next time, and updates the same one
        let ctx = context(&root, "Raise the latte price in menu.md", &[], 20_000);
        assert!(ctx.contains("- menu.md") && ctx.contains("<file path=\"menu.md\">\n# Menu\nLatte 4.50"), "{ctx}");
        assert!(ctx.contains("Markdown this file was made from"));
        let c2 = apply(&root, files_for("x", "Ada", "```menu.md\n# Menu\nLatte 4.90\n```", "md", true), 0, "Ada").unwrap();
        assert_eq!(c2.len(), 1);
        assert!(!c2[0].backup.is_empty());
        assert_eq!(std::fs::read_to_string(root.join("menu.md")).unwrap(), "# Menu\nLatte 4.90\n");
        assert_eq!(list(&root, 100).len(), 2, "history stays hidden");
        // someone edited it during a run: keep theirs, save ours next to it
        let c3 = apply(&root, files_for("x", "Milo", "```menu.md\nMilo's\n```", "md", true), 1, "Milo").unwrap();
        assert!(c3[0].conflict && c3[0].rel == "menu (Milo's version).md");
        undo(&root, &c3).unwrap();
        assert!(!root.join("menu (Milo's version).md").exists());
        undo(&root, &c2).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("menu.md")).unwrap(), "# Menu\nLatte 4.50\n");
        // a reply with no named file is saved under the task's name, the same file each time
        let f = files_for("Write the launch plan", "Ada", "We open in March.", "docx", true);
        assert_eq!(f[0].rel, "Write the launch plan.docx");
        assert_eq!(f[0].source.as_deref(), Some("# Write the launch plan\n\nWe open in March."));
        assert!(files_for("Plan", "Rui", "Plan: Ada does X.", "md", false).is_empty(), "a manager's plan isn't a file");
        let _ = std::fs::remove_dir_all(&root);
    }
}
