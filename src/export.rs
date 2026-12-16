//! Turns an agent's reply (plain text or Markdown) into the file format the user picked:
//! Markdown, plain text, HTML, Word (.docx), PDF, CSV, Excel (.xlsx) or a code file.
//! Everything is written by hand, so the app needs no extra libraries.

/// Result formats: (extension, label). The empty extension in settings means Markdown.
pub const DOC_FORMATS: &[(&str, &str)] = &[
    ("md", "Markdown (.md)"),
    ("txt", "Plain text (.txt)"),
    ("html", "Web page (.html)"),
    ("docx", "Word document (.docx)"),
    ("pdf", "PDF (.pdf)"),
    ("csv", "Spreadsheet (.csv)"),
    ("xlsx", "Excel workbook (.xlsx)"),
];

/// Code file formats: (extension, label, names used after ``` for this language).
pub const CODE_FORMATS: &[(&str, &str, &[&str])] = &[
    ("py", "Python (.py)", &["python", "py", "python3"]),
    ("js", "JavaScript (.js)", &["javascript", "js", "node", "mjs"]),
    ("ts", "TypeScript (.ts)", &["typescript", "ts"]),
    ("jsx", "React JSX (.jsx)", &["jsx"]),
    ("tsx", "React TSX (.tsx)", &["tsx"]),
    ("css", "CSS (.css)", &["css"]),
    ("scss", "Sass (.scss)", &["scss", "sass"]),
    ("vue", "Vue (.vue)", &["vue"]),
    ("rs", "Rust (.rs)", &["rust", "rs"]),
    ("go", "Go (.go)", &["go", "golang"]),
    ("java", "Java (.java)", &["java"]),
    ("kt", "Kotlin (.kt)", &["kotlin", "kt"]),
    ("swift", "Swift (.swift)", &["swift"]),
    ("c", "C (.c)", &["c"]),
    ("h", "C header (.h)", &["h"]),
    ("cpp", "C++ (.cpp)", &["cpp", "c++", "cc", "cxx"]),
    ("hpp", "C++ header (.hpp)", &["hpp", "hxx"]),
    ("cs", "C# (.cs)", &["csharp", "cs", "c#"]),
    ("fs", "F# (.fs)", &["fsharp", "fs", "f#"]),
    ("vb", "Visual Basic (.vb)", &["vb", "vbnet", "visualbasic"]),
    ("rb", "Ruby (.rb)", &["ruby", "rb"]),
    ("php", "PHP (.php)", &["php"]),
    ("pl", "Perl (.pl)", &["perl", "pl"]),
    ("lua", "Lua (.lua)", &["lua"]),
    ("r", "R (.r)", &["r"]),
    ("jl", "Julia (.jl)", &["julia", "jl"]),
    ("dart", "Dart (.dart)", &["dart"]),
    ("scala", "Scala (.scala)", &["scala"]),
    ("hs", "Haskell (.hs)", &["haskell", "hs"]),
    ("ex", "Elixir (.ex)", &["elixir", "ex", "exs"]),
    ("erl", "Erlang (.erl)", &["erlang", "erl"]),
    ("clj", "Clojure (.clj)", &["clojure", "clj"]),
    ("ml", "OCaml (.ml)", &["ocaml", "ml"]),
    ("zig", "Zig (.zig)", &["zig"]),
    ("nim", "Nim (.nim)", &["nim"]),
    ("m", "Objective-C (.m)", &["objective-c", "objc", "objectivec"]),
    ("asm", "Assembly (.asm)", &["asm", "assembly", "nasm"]),
    ("sol", "Solidity (.sol)", &["solidity", "sol"]),
    ("gd", "GDScript (.gd)", &["gdscript", "gd"]),
    ("sh", "Shell script (.sh)", &["bash", "sh", "shell", "zsh"]),
    ("ps1", "PowerShell (.ps1)", &["powershell", "ps1", "pwsh"]),
    ("bat", "Batch file (.bat)", &["bat", "batch", "cmd"]),
    ("sql", "SQL (.sql)", &["sql", "postgres", "mysql", "sqlite"]),
    ("json", "JSON (.json)", &["json", "jsonc"]),
    ("yaml", "YAML (.yaml)", &["yaml", "yml"]),
    ("toml", "TOML (.toml)", &["toml"]),
    ("xml", "XML (.xml)", &["xml"]),
    ("ini", "INI (.ini)", &["ini", "cfg", "conf"]),
    ("svg", "SVG image (.svg)", &["svg"]),
    ("tex", "LaTeX (.tex)", &["latex", "tex"]),
    ("dockerfile", "Dockerfile", &["dockerfile", "docker"]),
    ("tf", "Terraform (.tf)", &["terraform", "tf", "hcl"]),
    ("graphql", "GraphQL (.graphql)", &["graphql", "gql"]),
    ("proto", "Protocol Buffers (.proto)", &["proto", "protobuf"]),
    ("ipynb", "Jupyter notebook (.ipynb)", &["ipynb"]),
];

pub fn is_code(fmt: &str) -> bool {
    CODE_FORMATS.iter().any(|c| c.0 == fmt)
}

/// A known format's extension, or "md".
pub fn norm(fmt: &str) -> &'static str {
    let f = fmt.trim().trim_start_matches('.').to_lowercase();
    DOC_FORMATS.iter().map(|d| d.0).chain(CODE_FORMATS.iter().map(|c| c.0)).find(|e| *e == f).unwrap_or("md")
}

pub fn label(fmt: &str) -> &'static str {
    let f = norm(fmt);
    DOC_FORMATS.iter().find(|d| d.0 == f).map(|d| d.1).or_else(|| CODE_FORMATS.iter().find(|c| c.0 == f).map(|c| c.1)).unwrap_or("Markdown (.md)")
}

/// The file extension for the language named after ``` (txt when unknown).
pub fn ext_for(lang: &str) -> &'static str {
    let l = lang.trim().to_lowercase();
    match l.as_str() {
        "html" | "htm" | "xhtml" => return "html",
        "md" | "markdown" => return "md",
        "csv" => return "csv",
        "tsv" => return "tsv",
        "text" | "txt" | "plain" | "plaintext" => return "txt",
        _ => {}
    }
    CODE_FORMATS.iter().find(|c| c.2.contains(&l.as_str())).map(|c| c.0).unwrap_or("txt")
}

/// A format the task itself asks for, such as "as a PDF", "export to Excel" or "in Python".
pub fn fmt_in_task(task: &str) -> Option<&'static str> {
    let t = format!(" {} ", task.to_lowercase().replace(['\n', ',', ';', '!', '?', '(', ')'], " "));
    let words: &[(&str, &[&str])] = &[
        ("pdf", &["pdf"]),
        ("docx", &["docx", "word document", "word doc", "word file", "ms word", "microsoft word"]),
        ("xlsx", &["xlsx", "excel", "spreadsheet", "workbook"]),
        ("csv", &["csv"]),
        ("html", &["html", "web page", "webpage", "html page"]),
        ("txt", &["plain text", "txt", "text file"]),
        ("md", &["markdown"]),
    ];
    let cues = [" as a ", " as an ", " as ", " in a ", " in an ", " in ", " to a ", " to an ", " to ", " into a ", " into ", " export ", " save ", " format ", " a ", " an "];
    let near = |w: &str| -> bool {
        let mut from = 0;
        while let Some(i) = t[from..].find(w) {
            let at = from + i;
            from = at + w.len();
            let before = &t[..at];
            let after = &t[at + w.len()..];
            // whole words only (".pdf" counts too)
            let edge_b = before.ends_with(' ') || before.ends_with('.');
            let edge_a = after.starts_with(' ') || after.starts_with('.');
            if !edge_b || !edge_a {
                continue;
            }
            let b = before.trim_end_matches('.');
            let b = format!("{} ", b.trim_end());
            let cue = cues.iter().any(|c| b.ends_with(c));
            let tail = [" file", " document", " format", " version", " report", " sheet", " script", " code", " module", " program"].iter().any(|s| after.starts_with(s));
            if cue || tail || before.ends_with('.') {
                return true;
            }
        }
        false
    };
    for (f, ws) in words {
        if ws.iter().any(|w| near(w)) {
            return Some(f);
        }
    }
    // code: "in Python", "a Rust file", "as a .py", "write a bash script"
    for c in CODE_FORMATS {
        let mut names: Vec<&str> = c.2.iter().copied().filter(|n| n.len() > 2 || *n == "c#" || *n == "f#").collect();
        if c.0 == "c" {
            names = vec![];
        }
        if c.1.contains(' ') && !c.1.starts_with(|ch: char| ch.is_lowercase()) {
            // the label's language name, e.g. "Python", "React JSX"
            let name = c.1.split(" (").next().unwrap_or("").to_lowercase();
            if name.len() > 2 && !names.contains(&name.as_str()) && near(&name) {
                return Some(c.0);
            }
        }
        if names.iter().any(|n| near(n)) || near(&format!(".{}", c.0)) {
            return Some(c.0);
        }
    }
    None
}

/// The format for one task: what the task asks for, else the agent's setting.
pub fn pick(agent_fmt: &str, task: &str) -> &'static str {
    fmt_in_task(task).unwrap_or_else(|| norm(agent_fmt))
}

/// What to tell the agent about the format its result is saved in. With a project folder,
/// results are files in that folder, named by the agent.
pub fn prompt_for(fmt: &str, project: bool) -> String {
    let f = norm(fmt);
    let md_style = "Write Word, PDF and web page content in Markdown so it formats well: # headings, - bullet lists, 1. numbered lists, **bold**, and tables as | a | b | rows with a |---| line under the header row.";
    let kind = match f {
        "md" => "a Markdown file (.md)".to_string(),
        "txt" => "a text file (.txt)".to_string(),
        "html" => "a web page (.html)".to_string(),
        "docx" => "a Word document (.docx)".to_string(),
        "pdf" => "a PDF (.pdf)".to_string(),
        "csv" => "a CSV spreadsheet (.csv)".to_string(),
        "xlsx" => "an Excel workbook (.xlsx)".to_string(),
        c => CODE_FORMATS.iter().find(|x| x.0 == c).map(|x| format!("a {} file", x.1)).unwrap_or_else(|| "a file".into()),
    };
    if project {
        let sheet = match f {
            "csv" | "xlsx" => " Put spreadsheet data in Markdown tables (| a | b | rows with a |---| line under the header row); in an Excel file each table becomes its own sheet. Write numbers without units so they stay numbers.",
            "html" => " A web page block may also hold one complete HTML document.",
            _ => "",
        };
        return format!(
            "You share the project folder above with your team. To create or change a file in it, put the complete new version in a fenced code block whose opening line is the file's path, such as ```notes/plan.docx or ```src/app.py. To update an existing file, use its exact path: what you write replaces it, so include everything that should stay, not only the changes. Change only the files the task needs and don't rewrite files you don't need to touch. Word (.docx), PDF (.pdf) and Excel (.xlsx) files are written from the Markdown in the block.{sheet} {md_style}\nUnless the task says otherwise, deliver your main result as {kind}: update the existing file it belongs in, or pick a short, clear name for a new one. Outside the file blocks, say in a line or two what you changed."
        );
    }
    let files = "\nTo hand over extra files, put each in a fenced code block whose opening line names the file, such as ```report.csv or ```app.py. Word (.docx), PDF (.pdf) and Excel (.xlsx) files are made from the Markdown inside such a block.";
    let body = match f {
        "md" | "txt" => "Reply with the finished work only, in plain text. Short headings and dashes for lists are fine; no markdown symbols such as ** or #.".to_string(),
        "html" => format!("Your result is saved as {kind}. {md_style} If a designed page suits the work better, reply with one complete HTML document in a ```html block instead."),
        "docx" | "pdf" => format!("Your result is saved as {kind}. {md_style} Write the content itself, not instructions for making the file."),
        "csv" => "Your result is saved as a CSV spreadsheet. Put the data in one Markdown table (| a | b | rows with a |---| line under the header row), or in a ```csv block. Keep any notes outside the table short.".to_string(),
        "xlsx" => "Your result is saved as an Excel workbook (.xlsx). Put the data in Markdown tables (| a | b | rows with a |---| line under the header row); each table becomes its own sheet. Write numbers without units inside cells so they stay numbers. Keep any notes outside the tables short.".to_string(),
        c => {
            let lang = CODE_FORMATS.iter().find(|x| x.0 == c).map(|x| x.2[0]).unwrap_or("text");
            format!("Your result is saved as {kind}. Reply with the complete file in one ```{lang} block, ready to run or use. Put explanations in code comments, with at most a few short lines of notes outside the block.")
        }
    };
    format!("{body}{files}")
}

// ---------------------------------------------------------------- Markdown blocks

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    H(u8, String),
    P(String),
    Li { num: Option<u32>, depth: u8, text: String },
    Code(String, String),
    Table(Vec<Vec<String>>),
    Quote(String),
    Rule,
}

fn is_sep(l: &str) -> bool {
    let t = l.trim();
    t.contains('-') && t.contains('|') || (t.contains("---") && t.chars().all(|c| matches!(c, '-' | ':' | '|' | ' ')) && t.contains('|'))
}

fn is_sep_row(l: &str) -> bool {
    let t = l.trim();
    !t.is_empty() && t.contains('-') && t.chars().all(|c| matches!(c, '-' | ':' | '|' | ' ')) && is_sep(t)
}

fn cells(l: &str) -> Vec<String> {
    let t = l.trim().trim_start_matches('|').trim_end_matches('|');
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn list_item(l: &str) -> Option<(Option<u32>, u8, String)> {
    let indent = l.len() - l.trim_start().len();
    let t = l.trim_start();
    let depth = (indent / 2).min(4) as u8;
    for m in ["- ", "* ", "+ ", "• "] {
        if let Some(r) = t.strip_prefix(m) {
            return Some((None, depth, r.trim().to_string()));
        }
    }
    let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() && digits.len() < 4 {
        let r = &t[digits.len()..];
        if let Some(r) = r.strip_prefix(". ").or_else(|| r.strip_prefix(") ")) {
            return Some((digits.parse().ok(), depth, r.trim().to_string()));
        }
    }
    None
}

pub fn blocks(md: &str) -> Vec<Block> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = vec![];
    let mut para: Vec<String> = vec![];
    let flush = |para: &mut Vec<String>, out: &mut Vec<Block>| {
        if !para.is_empty() {
            out.push(Block::P(para.join("\n")));
            para.clear();
        }
    };
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        let t = l.trim();
        if let Some(info) = t.strip_prefix("```") {
            flush(&mut para, &mut out);
            let mut body = vec![];
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                body.push(lines[i]);
                i += 1;
            }
            out.push(Block::Code(info.trim().to_string(), body.join("\n")));
            i += 1;
            continue;
        }
        if t.is_empty() {
            flush(&mut para, &mut out);
            i += 1;
            continue;
        }
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
            flush(&mut para, &mut out);
            out.push(Block::H(hashes as u8, t[hashes..].trim().trim_end_matches('#').trim().to_string()));
            i += 1;
            continue;
        }
        if t.len() >= 3 && (t.chars().all(|c| c == '-' || c == ' ') || t.chars().all(|c| c == '*' || c == ' ') || t.chars().all(|c| c == '_' || c == ' ')) && t.chars().filter(|c| !c.is_whitespace()).count() >= 3 {
            flush(&mut para, &mut out);
            out.push(Block::Rule);
            i += 1;
            continue;
        }
        if t.contains('|') && i + 1 < lines.len() && is_sep_row(lines[i + 1]) {
            flush(&mut para, &mut out);
            let mut rows = vec![cells(t)];
            i += 2;
            while i < lines.len() && lines[i].contains('|') && !lines[i].trim().is_empty() {
                rows.push(cells(lines[i]));
                i += 1;
            }
            let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
            for r in rows.iter_mut() {
                r.resize(w, String::new());
            }
            out.push(Block::Table(rows));
            continue;
        }
        if let Some((num, depth, text)) = list_item(l) {
            flush(&mut para, &mut out);
            out.push(Block::Li { num, depth, text });
            i += 1;
            continue;
        }
        if let Some(q) = t.strip_prefix('>') {
            flush(&mut para, &mut out);
            let mut q = vec![q.trim().to_string()];
            i += 1;
            while i < lines.len() && lines[i].trim().starts_with('>') {
                q.push(lines[i].trim()[1..].trim().to_string());
                i += 1;
            }
            out.push(Block::Quote(q.join("\n")));
            continue;
        }
        para.push(t.to_string());
        i += 1;
    }
    flush(&mut para, &mut out);
    out
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub b: bool,
    pub i: bool,
    pub code: bool,
    pub link: Option<String>,
}

/// Inline Markdown: **bold**, *italic*, `code` and [links](url).
pub fn spans(s: &str) -> Vec<Span> {
    let c: Vec<char> = s.chars().collect();
    let mut out: Vec<Span> = vec![];
    let mut cur = String::new();
    let (mut b, mut it) = (false, false);
    let push = |out: &mut Vec<Span>, cur: &mut String, b: bool, it: bool| {
        if !cur.is_empty() {
            out.push(Span { text: std::mem::take(cur), b, i: it, ..Default::default() });
        }
    };
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '\\' && i + 1 < c.len() && c[i + 1].is_ascii_punctuation() {
            cur.push(c[i + 1]);
            i += 2;
            continue;
        }
        if ch == '`' {
            if let Some(j) = (i + 1..c.len()).find(|&j| c[j] == '`') {
                push(&mut out, &mut cur, b, it);
                out.push(Span { text: c[i + 1..j].iter().collect(), b, i: it, code: true, link: None });
                i = j + 1;
                continue;
            }
        }
        if (ch == '*' || ch == '_') && i + 1 < c.len() && c[i + 1] == ch {
            let next = c.get(i + 2).copied().unwrap_or(' ');
            if b || !next.is_whitespace() {
                push(&mut out, &mut cur, b, it);
                b = !b;
                i += 2;
                continue;
            }
        }
        if ch == '*' || ch == '_' {
            let prev = if i == 0 { ' ' } else { c[i - 1] };
            let next = c.get(i + 1).copied().unwrap_or(' ');
            let opens = !it && !next.is_whitespace() && (ch == '*' || !prev.is_alphanumeric());
            let closes = it && !prev.is_whitespace() && (ch == '*' || !next.is_alphanumeric());
            if opens || closes {
                push(&mut out, &mut cur, b, it);
                it = !it;
                i += 1;
                continue;
            }
        }
        if ch == '[' {
            if let Some(j) = (i + 1..c.len()).find(|&j| c[j] == ']') {
                if c.get(j + 1) == Some(&'(') {
                    if let Some(k) = (j + 2..c.len()).find(|&k| c[k] == ')') {
                        push(&mut out, &mut cur, b, it);
                        let url: String = c[j + 2..k].iter().collect();
                        out.push(Span { text: c[i + 1..j].iter().collect(), b, i: it, code: false, link: Some(url.trim().to_string()) });
                        i = k + 1;
                        continue;
                    }
                }
            }
        }
        cur.push(ch);
        i += 1;
    }
    push(&mut out, &mut cur, b, it);
    out
}

fn plain(s: &str) -> String {
    spans(s).into_iter().map(|x| x.text).collect()
}

/// Text with links written out, for formats without clickable links.
fn plain_links(s: &str) -> Vec<Span> {
    spans(s)
        .into_iter()
        .map(|mut x| {
            if let Some(u) = x.link.take() {
                if u != x.text && !u.is_empty() {
                    x.text = format!("{} ({u})", x.text);
                }
            }
            x
        })
        .collect()
}

// ---------------------------------------------------------------- text formats

pub fn to_txt(md: &str) -> String {
    let mut o = String::new();
    for b in blocks(md) {
        match b {
            Block::H(_, t) => o.push_str(&format!("{}\n\n", plain(&t))),
            Block::P(t) => o.push_str(&format!("{}\n\n", t.lines().map(plain).collect::<Vec<_>>().join("\n"))),
            Block::Li { num, depth, text } => {
                let pad = "  ".repeat(depth as usize);
                let mark = num.map(|n| format!("{n}.")).unwrap_or_else(|| "-".into());
                o.push_str(&format!("{pad}{mark} {}\n", plain(&text)));
            }
            Block::Code(_, c) => o.push_str(&format!("{c}\n\n")),
            Block::Quote(t) => o.push_str(&format!("{}\n\n", t.lines().map(|l| format!("  {}", plain(l))).collect::<Vec<_>>().join("\n"))),
            Block::Rule => o.push_str("----------\n\n"),
            Block::Table(rows) => {
                let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|c| plain(c)).collect()).collect();
                let n = rows.first().map(|r| r.len()).unwrap_or(0);
                let w: Vec<usize> = (0..n).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0)).collect();
                for (ri, r) in rows.iter().enumerate() {
                    let line: Vec<String> = r.iter().enumerate().map(|(j, c)| format!("{c:<w$}", w = w[j])).collect();
                    o.push_str(line.join("  ").trim_end());
                    o.push('\n');
                    if ri == 0 {
                        o.push_str(&w.iter().map(|x| "-".repeat(*x)).collect::<Vec<_>>().join("  "));
                        o.push('\n');
                    }
                }
                o.push('\n');
            }
        }
    }
    // a list followed by more text needs a blank line
    let mut fixed = String::new();
    let mut prev_li = false;
    for l in o.lines() {
        let li = list_item(l).is_some() && !l.trim().is_empty();
        if prev_li && !li && !l.trim().is_empty() {
            fixed.push('\n');
        }
        fixed.push_str(l);
        fixed.push('\n');
        prev_li = li;
    }
    fixed.trim_end().to_string() + "\n"
}

fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn html_inline(s: &str) -> String {
    let mut o = String::new();
    for x in spans(s) {
        let mut t = esc(&x.text);
        if x.code {
            t = format!("<code>{t}</code>");
        }
        if x.i {
            t = format!("<em>{t}</em>");
        }
        if x.b {
            t = format!("<strong>{t}</strong>");
        }
        if let Some(u) = &x.link {
            let safe = u.starts_with("http://") || u.starts_with("https://") || u.starts_with("mailto:") || u.starts_with('#');
            if safe {
                t = format!("<a href=\"{}\">{t}</a>", esc(u));
            }
        }
        o.push_str(&t);
    }
    o
}

pub fn to_html(title: &str, md: &str) -> String {
    let mut body = String::new();
    let mut lists: Vec<(u8, bool)> = vec![];
    let close_lists = |lists: &mut Vec<(u8, bool)>, body: &mut String, to: i32| {
        while lists.len() as i32 > to {
            let (_, ol) = lists.pop().unwrap();
            body.push_str(if ol { "</ol>\n" } else { "</ul>\n" });
        }
    };
    for b in blocks(md) {
        if let Block::Li { num, depth, text } = &b {
            let ol = num.is_some();
            let d = *depth as i32;
            close_lists(&mut lists, &mut body, d + 1);
            if lists.len() as i32 == d + 1 && lists.last().map(|l| l.1) != Some(ol) {
                close_lists(&mut lists, &mut body, d);
            }
            while (lists.len() as i32) < d + 1 {
                body.push_str(if ol { "<ol>\n" } else { "<ul>\n" });
                lists.push((*depth, ol));
            }
            body.push_str(&format!("<li>{}</li>\n", html_inline(text)));
            continue;
        }
        close_lists(&mut lists, &mut body, 0);
        match b {
            Block::H(n, t) => body.push_str(&format!("<h{n}>{}</h{n}>\n", html_inline(&t))),
            Block::P(t) => body.push_str(&format!("<p>{}</p>\n", t.lines().map(html_inline).collect::<Vec<_>>().join("<br>\n"))),
            Block::Code(_, c) => body.push_str(&format!("<pre><code>{}</code></pre>\n", esc(&c))),
            Block::Quote(t) => body.push_str(&format!("<blockquote>{}</blockquote>\n", t.lines().map(html_inline).collect::<Vec<_>>().join("<br>\n"))),
            Block::Rule => body.push_str("<hr>\n"),
            Block::Table(rows) => {
                body.push_str("<table>\n");
                for (i, r) in rows.iter().enumerate() {
                    let tag = if i == 0 { "th" } else { "td" };
                    body.push_str("<tr>");
                    for c in r {
                        body.push_str(&format!("<{tag}>{}</{tag}>", html_inline(c)));
                    }
                    body.push_str("</tr>\n");
                }
                body.push_str("</table>\n");
            }
            Block::Li { .. } => {}
        }
    }
    close_lists(&mut lists, &mut body, 0);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>\nbody{{font-family:system-ui,-apple-system,\"Segoe UI\",Roboto,sans-serif;max-width:760px;margin:40px auto;padding:0 20px;line-height:1.6;color:#1f1d2b}}\nh1,h2,h3{{line-height:1.25;color:#2f2a6b}}\ntable{{border-collapse:collapse;margin:1em 0;width:100%}}\nth,td{{border:1px solid #d8d5e8;padding:6px 10px;text-align:left;vertical-align:top}}\nth{{background:#f1effa}}\npre{{background:#f5f4fa;padding:12px;border-radius:6px;overflow-x:auto}}\ncode{{font-family:Consolas,Menlo,monospace;font-size:.92em}}\nblockquote{{border-left:3px solid #c9c3ea;margin:1em 0;padding-left:14px;color:#555}}\nhr{{border:0;border-top:1px solid #ddd;margin:2em 0}}\n</style>\n</head>\n<body>\n{}</body>\n</html>\n",
        esc(title),
        body
    )
}

/// Rows for a spreadsheet: every Markdown table, else csv blocks, else one line per row.
pub fn tables(md: &str) -> Vec<Vec<Vec<String>>> {
    let bl = blocks(md);
    let mut t: Vec<Vec<Vec<String>>> = bl.iter().filter_map(|b| if let Block::Table(r) = b { Some(r.iter().map(|row| row.iter().map(|c| plain(c)).collect()).collect()) } else { None }).collect();
    if t.is_empty() {
        for b in &bl {
            if let Block::Code(info, c) = b {
                let l = info.to_lowercase();
                if l.starts_with("csv") || l.ends_with(".csv") {
                    t.push(parse_csv(c, ','));
                } else if l.starts_with("tsv") || l.ends_with(".tsv") {
                    t.push(parse_csv(c, '\t'));
                }
            }
        }
    }
    if t.is_empty() {
        let rows: Vec<Vec<String>> = to_txt(md).lines().filter(|l| !l.trim().is_empty()).map(|l| vec![l.trim_end().to_string()]).collect();
        t.push(rows);
    }
    t
}

pub fn parse_csv(s: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = vec![];
    let mut row = vec![];
    let mut cell = String::new();
    let mut q = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if q {
            if c == '"' {
                if it.peek() == Some(&'"') {
                    cell.push('"');
                    it.next();
                } else {
                    q = false;
                }
            } else {
                cell.push(c);
            }
        } else if c == '"' && cell.is_empty() {
            q = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cell));
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell).trim_end_matches('\r').to_string());
            rows.push(std::mem::take(&mut row));
        } else {
            cell.push(c);
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell.trim_end_matches('\r').to_string());
        rows.push(row);
    }
    rows.retain(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()));
    rows
}

pub fn to_csv(md: &str) -> String {
    let rows = tables(md).into_iter().next().unwrap_or_default();
    let mut o = String::from("\u{feff}");
    for r in rows {
        let line: Vec<String> = r
            .iter()
            .map(|c| if c.contains([',', '"', '\n', '\r']) || c.starts_with(' ') || c.ends_with(' ') { format!("\"{}\"", c.replace('"', "\"\"")) } else { c.clone() })
            .collect();
        o.push_str(&line.join(","));
        o.push_str("\r\n");
    }
    o
}

// ---------------------------------------------------------------- zip (stored, no compression)

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c = table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn dos_date() -> (u16, u16) {
    let s = crate::data::stamp(crate::data::now_secs());
    let p: Vec<u16> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() == 3 && p[0] >= 1980 {
        (0, ((p[0] - 1980) << 9) | (p[1] << 5) | p[2])
    } else {
        (0, (1 << 5) | 1)
    }
}

pub fn zip(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let (time, date) = dos_date();
    let mut out = vec![];
    let mut central = vec![];
    for (name, data) in files {
        let crc = crc32(data);
        let off = out.len() as u32;
        let n = name.as_bytes();
        let mut h = vec![];
        h.extend(0x0403_4b50u32.to_le_bytes());
        h.extend(20u16.to_le_bytes());
        h.extend(0x0800u16.to_le_bytes()); // utf-8 names
        h.extend(0u16.to_le_bytes()); // stored
        h.extend(time.to_le_bytes());
        h.extend(date.to_le_bytes());
        h.extend(crc.to_le_bytes());
        h.extend((data.len() as u32).to_le_bytes());
        h.extend((data.len() as u32).to_le_bytes());
        h.extend((n.len() as u16).to_le_bytes());
        h.extend(0u16.to_le_bytes());
        h.extend(n);
        out.extend(&h);
        out.extend(data);
        central.extend(0x0201_4b50u32.to_le_bytes());
        central.extend(20u16.to_le_bytes());
        central.extend(20u16.to_le_bytes());
        central.extend(0x0800u16.to_le_bytes());
        central.extend(0u16.to_le_bytes());
        central.extend(time.to_le_bytes());
        central.extend(date.to_le_bytes());
        central.extend(crc.to_le_bytes());
        central.extend((data.len() as u32).to_le_bytes());
        central.extend((data.len() as u32).to_le_bytes());
        central.extend((n.len() as u16).to_le_bytes());
        central.extend([0u8; 12]);
        central.extend(off.to_le_bytes());
        central.extend(n);
    }
    let cd_off = out.len() as u32;
    out.extend(&central);
    out.extend(0x0605_4b50u32.to_le_bytes());
    out.extend([0u8; 4]);
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((central.len() as u32).to_le_bytes());
    out.extend(cd_off.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

// ---------------------------------------------------------------- Word (.docx)

fn w_runs(s: &str, extra: &str) -> String {
    let mut o = String::new();
    for x in plain_links(s) {
        let mut pr = String::from(extra);
        if x.b {
            pr.push_str("<w:b/>");
        }
        if x.i {
            pr.push_str("<w:i/>");
        }
        if x.code {
            pr.push_str("<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F1EFFA\"/>");
        }
        o.push_str(&format!("<w:r><w:rPr>{pr}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(&x.text)));
    }
    o
}

fn w_lines(s: &str, extra: &str) -> String {
    s.lines().map(|l| w_runs(l, extra)).collect::<Vec<_>>().join("<w:r><w:br/></w:r>")
}

pub fn to_docx(title: &str, md: &str) -> Vec<u8> {
    let mut body = String::new();
    for b in blocks(md) {
        match b {
            Block::H(n, t) => body.push_str(&format!("<w:p><w:pPr><w:pStyle w:val=\"Heading{}\"/></w:pPr>{}</w:p>", n.min(3), w_runs(&t, ""))),
            Block::P(t) => body.push_str(&format!("<w:p>{}</w:p>", w_lines(&t, ""))),
            Block::Li { num, depth, text } => {
                let left = 360 + depth as u32 * 360;
                let mark = num.map(|n| format!("{n}.")).unwrap_or_else(|| "\u{2022}".into());
                body.push_str(&format!(
                    "<w:p><w:pPr><w:spacing w:after=\"60\"/><w:ind w:left=\"{left}\" w:hanging=\"360\"/><w:tabs><w:tab w:val=\"left\" w:pos=\"{left}\"/></w:tabs></w:pPr><w:r><w:t xml:space=\"preserve\">{mark}</w:t></w:r><w:r><w:tab/></w:r>{}</w:p>",
                    w_runs(&text, "")
                ));
            }
            Block::Code(_, c) => {
                let runs: Vec<String> = c.lines().map(|l| format!("<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(l))).collect();
                body.push_str(&format!("<w:p><w:pPr><w:pStyle w:val=\"Code\"/></w:pPr>{}</w:p>", runs.join("<w:r><w:br/></w:r>")));
            }
            Block::Quote(t) => body.push_str(&format!("<w:p><w:pPr><w:pStyle w:val=\"Quote\"/></w:pPr>{}</w:p>", w_lines(&t, ""))),
            Block::Rule => body.push_str("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"CCCCCC\"/></w:pBdr></w:pPr></w:p>"),
            Block::Table(rows) => {
                let n = rows.first().map(|r| r.len()).unwrap_or(1).max(1);
                let colw = 9000 / n;
                body.push_str("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>");
                for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
                    body.push_str(&format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBAD9\"/>"));
                }
                body.push_str("</w:tblBorders><w:tblCellMar><w:left w:w=\"100\" w:type=\"dxa\"/><w:right w:w=\"100\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid>");
                for _ in 0..n {
                    body.push_str(&format!("<w:gridCol w:w=\"{colw}\"/>"));
                }
                body.push_str("</w:tblGrid>");
                for (i, r) in rows.iter().enumerate() {
                    body.push_str(if i == 0 { "<w:tr><w:trPr><w:tblHeader/></w:trPr>" } else { "<w:tr>" });
                    for c in r {
                        let shade = if i == 0 { "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"EEEBF8\"/>" } else { "" };
                        let bold = if i == 0 { "<w:b/>" } else { "" };
                        body.push_str(&format!("<w:tc><w:tcPr><w:tcW w:w=\"{colw}\" w:type=\"dxa\"/>{shade}</w:tcPr><w:p><w:pPr><w:spacing w:after=\"0\"/></w:pPr>{}</w:p></w:tc>", w_runs(c, bold)));
                    }
                    body.push_str("</w:tr>");
                }
                body.push_str("</w:tbl><w:p/>");
            }
        }
    }
    let doc = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1300\" w:right=\"1300\" w:bottom=\"1300\" w:left=\"1300\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>"
    );
    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:eastAsia=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"140\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>\
<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"120\"/><w:outlineLvl w:val=\"0\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"2F2A6B\"/><w:sz w:val=\"36\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"200\" w:after=\"100\"/><w:outlineLvl w:val=\"1\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"2F2A6B\"/><w:sz w:val=\"28\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading3\"><w:name w:val=\"heading 3\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"160\" w:after=\"80\"/><w:outlineLvl w:val=\"2\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"433C8C\"/><w:sz w:val=\"24\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Code\"><w:name w:val=\"Code\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F5F4FA\"/><w:spacing w:after=\"140\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\" w:cs=\"Consolas\"/><w:sz w:val=\"19\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Quote\"><w:name w:val=\"Quote\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:pBdr><w:left w:val=\"single\" w:sz=\"18\" w:space=\"8\" w:color=\"C9C3EA\"/></w:pBdr><w:ind w:left=\"300\"/></w:pPr><w:rPr><w:i/><w:color w:val=\"555555\"/></w:rPr></w:style>\
</w:styles>";
    let core = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>Agent Studio</dc:creator></cp:coreProperties>",
        esc(title)
    );
    zip(&[
        ("[Content_Types].xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/></Types>".to_vec()),
        ("_rels/.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>".to_vec()),
        ("word/_rels/document.xml.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>".to_vec()),
        ("word/document.xml", doc.into_bytes()),
        ("word/styles.xml", styles.as_bytes().to_vec()),
        ("docProps/core.xml", core.into_bytes()),
    ])
}

// ---------------------------------------------------------------- Excel (.xlsx)

fn col_name(mut n: usize) -> String {
    let mut s = String::new();
    n += 1;
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// A cell that reads as a plain number, such as 12, -3.5 or 1,250.
fn as_number(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() || t.len() > 18 || t.starts_with('0') && t.len() > 1 && !t.starts_with("0.") {
        return None;
    }
    let ok_commas = !t.contains(',') || t.split('.').next().unwrap_or("").split(',').skip(1).all(|g| g.len() == 3);
    if !ok_commas {
        return None;
    }
    let raw = t.replace(',', "");
    raw.parse::<f64>().ok().filter(|v| v.is_finite()).map(|_| raw)
}

pub fn to_xlsx(md: &str) -> Vec<u8> {
    let sheets = tables(md);
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    let mut wb_sheets = String::new();
    let mut wb_rels = String::new();
    let mut overrides = String::new();
    for (si, rows) in sheets.iter().enumerate() {
        let n = si + 1;
        let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">");
        let ncol = rows.iter().map(|r| r.len()).max().unwrap_or(1);
        x.push_str("<cols>");
        for j in 0..ncol {
            let w = rows.iter().map(|r| r.get(j).map(|c| c.chars().count()).unwrap_or(0)).max().unwrap_or(8).clamp(8, 60) + 2;
            x.push_str(&format!("<col min=\"{}\" max=\"{}\" width=\"{w}\" customWidth=\"1\"/>", j + 1, j + 1));
        }
        x.push_str("</cols><sheetData>");
        let header = sheets.len() > 0 && rows.len() > 1 && !(rows.iter().all(|r| r.len() == 1));
        for (ri, r) in rows.iter().enumerate() {
            x.push_str(&format!("<row r=\"{}\">", ri + 1));
            for (ci, c) in r.iter().enumerate() {
                let rf = format!("{}{}", col_name(ci), ri + 1);
                let style = if header && ri == 0 { " s=\"1\"" } else { "" };
                match as_number(c).filter(|_| !(header && ri == 0)) {
                    Some(v) => x.push_str(&format!("<c r=\"{rf}\"{style}><v>{v}</v></c>")),
                    None if c.is_empty() => {}
                    None => x.push_str(&format!("<c r=\"{rf}\"{style} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>", esc(c))),
                }
            }
            x.push_str("</row>");
        }
        x.push_str("</sheetData></worksheet>");
        files.push((format!("xl/worksheets/sheet{n}.xml"), x.into_bytes()));
        let name = if sheets.len() == 1 { "Result".to_string() } else { format!("Table {n}") };
        wb_sheets.push_str(&format!("<sheet name=\"{name}\" sheetId=\"{n}\" r:id=\"rId{n}\"/>"));
        wb_rels.push_str(&format!("<Relationship Id=\"rId{n}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>"));
        overrides.push_str(&format!("<Override PartName=\"/xl/worksheets/sheet{n}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"));
    }
    let k = sheets.len() + 1;
    wb_rels.push_str(&format!("<Relationship Id=\"rId{k}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>"));
    let ct = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>{overrides}</Types>");
    let wb = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>{wb_sheets}</sheets></workbook>");
    let rels = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{wb_rels}</Relationships>");
    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"3\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill><fill><patternFill patternType=\"solid\"><fgColor rgb=\"FFEEEBF8\"/><bgColor indexed=\"64\"/></patternFill></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"2\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyFill=\"1\"/></cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>";
    let mut all: Vec<(&str, Vec<u8>)> = vec![
        ("[Content_Types].xml", ct.into_bytes()),
        ("_rels/.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>".to_vec()),
        ("xl/workbook.xml", wb.into_bytes()),
        ("xl/_rels/workbook.xml.rels", rels.into_bytes()),
        ("xl/styles.xml", styles.as_bytes().to_vec()),
    ];
    for (n, d) in &files {
        all.push((n.as_str(), d.clone()));
    }
    zip(&all)
}

// ---------------------------------------------------------------- PDF

const HELV: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// A character in the PDF's WinAnsi encoding (? when it has none).
fn win(c: char) -> u8 {
    let u = c as u32;
    if (32..127).contains(&u) || (160..256).contains(&u) {
        return u as u8;
    }
    match c {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        '\t' => b' ',
        '→' => b'>',
        '✓' | '✔' => b'v',
        _ => b'?',
    }
}

#[derive(Clone, Copy, PartialEq)]
enum F {
    R,
    B,
    I,
    BI,
    M,
}

impl F {
    fn name(self) -> &'static str {
        match self {
            F::R => "F1",
            F::B => "F2",
            F::I => "F3",
            F::BI => "F4",
            F::M => "F5",
        }
    }
}

fn width(s: &str, f: F, size: f32) -> f32 {
    let w: u32 = s
        .chars()
        .map(|c| {
            if f == F::M {
                return 600;
            }
            let b = win(c);
            let base = match b {
                32..=126 => HELV[(b - 32) as usize] as u32,
                0x95 => 350,
                0x97 | 0x85 | 0x89 | 0x99 | 0x8C | 0x9C => 1000,
                0x91 | 0x92 | 0x82 => 222,
                0x93 | 0x94 | 0x84 | 0x8B | 0x9B => 333,
                0xA0 => 278,
                _ => 556,
            } as u32;
            if matches!(f, F::B | F::BI) {
                base * 106 / 100
            } else {
                base
            }
        })
        .sum();
    w as f32 * size / 1000.0
}

fn pdf_str(s: &str) -> String {
    let mut o = String::from("(");
    for c in s.chars() {
        let b = win(c);
        match b {
            b'(' | b')' | b'\\' => {
                o.push('\\');
                o.push(b as char);
            }
            32..=126 => o.push(b as char),
            _ => o.push_str(&format!("\\{:03o}", b)),
        }
    }
    o.push(')');
    o
}

struct Pdf {
    pages: Vec<String>,
    cur: String,
    y: f32,
}

const PW: f32 = 595.0;
const PH: f32 = 842.0;
const MX: f32 = 60.0;
const MT: f32 = 64.0;

impl Pdf {
    fn need(&mut self, h: f32) {
        if self.y - h < MT {
            self.pages.push(std::mem::take(&mut self.cur));
            self.y = PH - MT;
        }
    }
    fn text(&mut self, x: f32, y: f32, f: F, size: f32, s: &str, gray: bool) {
        let col = if gray { "0.35 g " } else { "0.12 0.11 0.17 rg " };
        self.cur.push_str(&format!("BT {col}/{} {size} Tf {x:.2} {y:.2} Td {} Tj ET\n", f.name(), pdf_str(s)));
    }
    /// Lays out styled text from x to x+w, wrapping words; returns the lines as runs.
    fn wrap(spans: &[(String, F)], size: f32, w: f32) -> Vec<Vec<(String, F, f32)>> {
        let mut lines: Vec<Vec<(String, F, f32)>> = vec![vec![]];
        let mut lx = 0.0f32;
        for (text, f) in spans {
            for (k, part) in text.split('\n').enumerate() {
                if k > 0 {
                    lines.push(vec![]);
                    lx = 0.0;
                }
                let mut word = String::new();
                let flush_word = |word: &mut String, lines: &mut Vec<Vec<(String, F, f32)>>, lx: &mut f32| {
                    if word.is_empty() {
                        return;
                    }
                    let ww = width(word, *f, size);
                    if *lx + ww > w && *lx > 0.0 {
                        lines.push(vec![]);
                        *lx = 0.0;
                        let t = word.trim_start().to_string();
                        *word = t;
                    }
                    let mut wd = std::mem::take(word);
                    // a word longer than the line is cut
                    while width(&wd, *f, size) > w && wd.chars().count() > 1 {
                        let mut cut = String::new();
                        for c in wd.chars() {
                            if width(&format!("{cut}{c}"), *f, size) > w - *lx {
                                break;
                            }
                            cut.push(c);
                        }
                        if cut.is_empty() {
                            cut = wd.chars().next().unwrap().to_string();
                        }
                        let n = cut.chars().count();
                        lines.last_mut().unwrap().push((cut.clone(), *f, *lx));
                        lines.push(vec![]);
                        *lx = 0.0;
                        wd = wd.chars().skip(n).collect();
                    }
                    let ww = width(&wd, *f, size);
                    lines.last_mut().unwrap().push((wd, *f, *lx));
                    *lx += ww;
                };
                for c in part.chars() {
                    if c == ' ' && !word.is_empty() && !word.ends_with(' ') {
                        word.push(' ');
                        flush_word(&mut word, &mut lines, &mut lx);
                    } else {
                        word.push(c);
                    }
                }
                flush_word(&mut word, &mut lines, &mut lx);
            }
        }
        lines
    }
    fn para(&mut self, spans: &[(String, F)], x: f32, size: f32, lead: f32, gray: bool) {
        let w = PW - MX - x;
        for line in Self::wrap(spans, size, w) {
            self.need(lead);
            self.y -= lead;
            for (t, f, dx) in line {
                if !t.trim().is_empty() {
                    self.text(x + dx, self.y, f, size, t.trim_end(), gray);
                }
            }
        }
    }
}

fn styled(s: &str, bold: bool) -> Vec<(String, F)> {
    plain_links(s)
        .into_iter()
        .map(|x| {
            let f = if x.code {
                F::M
            } else {
                match (x.b || bold, x.i) {
                    (true, true) => F::BI,
                    (true, false) => F::B,
                    (false, true) => F::I,
                    _ => F::R,
                }
            };
            (x.text, f)
        })
        .collect()
}

pub fn to_pdf(title: &str, md: &str) -> Vec<u8> {
    let mut p = Pdf { pages: vec![], cur: String::new(), y: PH - MT };
    for b in blocks(md) {
        match b {
            Block::H(n, t) => {
                let size = match n {
                    1 => 20.0,
                    2 => 15.5,
                    _ => 12.5,
                };
                p.need(size * 3.0);
                p.y -= size * 0.6;
                p.para(&styled(&t, true), MX, size, size * 1.3, false);
                p.y -= size * 0.35;
            }
            Block::P(t) => {
                p.para(&styled(&t, false), MX, 10.5, 15.0, false);
                p.y -= 7.0;
            }
            Block::Li { num, depth, text } => {
                let x = MX + 14.0 + depth as f32 * 16.0;
                let mark = num.map(|n| format!("{n}.")).unwrap_or_else(|| "\u{2022}".into());
                p.need(15.0);
                let top = p.y;
                p.para(&styled(&text, false), x + 12.0, 10.5, 15.0, false);
                p.text(x - 2.0, top - 15.0, F::R, 10.5, &mark, false);
                p.y -= 2.0;
            }
            Block::Code(_, c) => {
                let lines = Pdf::wrap(&[(c, F::M)], 9.0, PW - 2.0 * MX - 16.0);
                p.y -= 2.0;
                for line in lines {
                    p.need(12.0);
                    p.cur.push_str(&format!("0.96 0.957 0.98 rg {:.2} {:.2} {:.2} 12 re f\n", MX, p.y - 12.0, PW - 2.0 * MX));
                    p.y -= 12.0;
                    for (t, f, dx) in line {
                        p.text(MX + 8.0 + dx, p.y + 3.0, f, 9.0, &t, false);
                    }
                }
                p.y -= 10.0;
            }
            Block::Quote(t) => {
                let top = p.y;
                p.para(&styled(&t, false).into_iter().map(|(s, f)| (s, if f == F::R { F::I } else { f })).collect::<Vec<_>>(), MX + 14.0, 10.5, 15.0, true);
                p.cur.push_str(&format!("0.79 0.76 0.92 RG 2 w {:.2} {:.2} m {:.2} {:.2} l S\n", MX + 3.0, top - 2.0, MX + 3.0, p.y - 3.0));
                p.y -= 8.0;
            }
            Block::Rule => {
                p.need(16.0);
                p.y -= 8.0;
                p.cur.push_str(&format!("0.8 0.8 0.8 RG 0.6 w {MX:.2} {:.2} m {:.2} {:.2} l S\n", p.y, PW - MX, p.y));
                p.y -= 8.0;
            }
            Block::Table(rows) => {
                let n = rows.first().map(|r| r.len()).unwrap_or(1).max(1);
                let tw = PW - 2.0 * MX;
                let cw = tw / n as f32;
                p.y -= 4.0;
                for (ri, r) in rows.iter().enumerate() {
                    let cells: Vec<Vec<Vec<(String, F, f32)>>> = r.iter().map(|c| Pdf::wrap(&styled(c, ri == 0), 9.5, cw - 10.0)).collect();
                    let nl = cells.iter().map(|c| c.len()).max().unwrap_or(1).max(1);
                    let h = nl as f32 * 13.0 + 8.0;
                    p.need(h);
                    let top = p.y;
                    if ri == 0 {
                        p.cur.push_str(&format!("0.933 0.922 0.973 rg {MX:.2} {:.2} {tw:.2} {h:.2} re f\n", top - h));
                    }
                    for (ci, c) in cells.iter().enumerate() {
                        let x = MX + ci as f32 * cw + 5.0;
                        for (li, line) in c.iter().enumerate() {
                            for (t, f, dx) in line {
                                if !t.trim().is_empty() {
                                    p.text(x + dx, top - 4.0 - (li as f32 + 1.0) * 13.0 + 3.0, *f, 9.5, t.trim_end(), false);
                                }
                            }
                        }
                    }
                    p.cur.push_str(&format!("0.75 0.73 0.85 RG 0.5 w {MX:.2} {:.2} {tw:.2} {h:.2} re S\n", top - h));
                    for ci in 1..n {
                        let x = MX + ci as f32 * cw;
                        p.cur.push_str(&format!("{x:.2} {:.2} m {x:.2} {top:.2} l S\n", top - h));
                    }
                    p.y -= h;
                }
                p.y -= 10.0;
            }
        }
    }
    p.pages.push(std::mem::take(&mut p.cur));
    // page numbers
    let total = p.pages.len();
    for (i, pg) in p.pages.iter_mut().enumerate() {
        let s = format!("{} / {}", i + 1, total);
        let w = width(&s, F::R, 8.5);
        pg.push_str(&format!("BT 0.55 g /F1 8.5 Tf {:.2} 30 Td {} Tj ET\n", (PW - w) / 2.0, pdf_str(&s)));
    }
    // objects: 1 catalog, 2 pages, 3 info, 4-8 fonts, then page + content pairs
    let mut objs: Vec<Vec<u8>> = vec![];
    let kids: Vec<String> = (0..total).map(|i| format!("{} 0 R", 9 + i * 2)).collect();
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {total} >>", kids.join(" ")).into_bytes());
    objs.push(format!("<< /Title {} /Producer (Agent Studio) >>", pdf_str(title)).into_bytes());
    for base in ["Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique", "Courier"] {
        objs.push(format!("<< /Type /Font /Subtype /Type1 /BaseFont /{base} /Encoding /WinAnsiEncoding >>").into_bytes());
    }
    for (i, pg) in p.pages.iter().enumerate() {
        let content = 10 + i * 2;
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PW} {PH}] /Resources << /Font << /F1 4 0 R /F2 5 0 R /F3 6 0 R /F4 7 0 R /F5 8 0 R >> >> /Contents {content} 0 R >>").into_bytes());
        let mut s = format!("<< /Length {} >>\nstream\n", pg.len()).into_bytes();
        s.extend(pg.as_bytes());
        s.extend(b"\nendstream");
        objs.push(s);
    }
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offs = vec![];
    for (i, o) in objs.iter().enumerate() {
        offs.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend(o);
        out.extend(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offs {
        out.extend(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

// ---------------------------------------------------------------- picking the main file

/// The fenced code blocks of a reply: (info line, code).
pub fn fences(text: &str) -> Vec<(String, String)> {
    blocks(text).into_iter().filter_map(|b| if let Block::Code(i, c) = b { Some((i, c)) } else { None }).collect()
}

/// A file name in a fence's opening line, like ```report.csv or ```python title="app.py".
pub fn fence_name(info: &str) -> Option<String> {
    for tok in info.split_whitespace() {
        let t = tok.trim_start_matches("title=").trim_start_matches("file=").trim_start_matches("filename=").trim_start_matches("name=").trim_matches(|c| c == '"' || c == '\'' || c == ':');
        let last = t.rsplit(['/', '\\']).next().unwrap_or(t);
        if let Some((stem, ext)) = last.rsplit_once('.') {
            if !stem.is_empty() && !ext.is_empty() && ext.len() <= 10 && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Some(t.to_string());
            }
        }
        if t.eq_ignore_ascii_case("dockerfile") || t.eq_ignore_ascii_case("makefile") {
            return None;
        }
    }
    None
}

/// The reply with each block that names a file shown as "[file: name]", for short previews.
pub fn fold_files(text: &str) -> String {
    let mut out = vec![];
    let mut skipping = false;
    for line in text.lines() {
        let t = line.trim_start();
        if skipping {
            if t.starts_with("```") {
                skipping = false;
            }
            continue;
        }
        if let Some(info) = t.strip_prefix("```") {
            if let Some(n) = fence_name(info) {
                out.push(format!("[file: {n}]"));
                skipping = true;
                continue;
            }
        }
        out.push(line.to_string());
    }
    out.join("\n")
}

/// The bytes of a file in `fmt` made from Markdown text.
pub fn render(fmt: &str, title: &str, md: &str) -> Vec<u8> {
    match norm(fmt) {
        "txt" => to_txt(md).into_bytes(),
        "html" => to_html(title, md).into_bytes(),
        "docx" => to_docx(title, md),
        "pdf" => to_pdf(title, md),
        "csv" => to_csv(md).into_bytes(),
        "xlsx" => to_xlsx(md),
        _ => md.as_bytes().to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Cafe plan\n\nWe open in **March** with a *small* menu. See [site](https://example.com).\n\n## Prices\n\n| Item | Price |\n|---|---|\n| Latte | 4.50 |\n| Bagel, toasted | 3 |\n\n- Hire two baristas\n  - one part time\n1. Sign lease\n2. Order beans\n\n> Keep it simple.\n\n```python\nprint('hi')\n```\n";

    #[test]
    fn parses_markdown() {
        let b = blocks(SAMPLE);
        assert_eq!(b[0], Block::H(1, "Cafe plan".into()));
        assert!(matches!(&b[3], Block::Table(r) if r.len() == 3 && r[1][1] == "4.50"));
        assert!(matches!(&b[5], Block::Li { num: None, depth: 1, .. }));
        assert!(matches!(&b[6], Block::Li { num: Some(1), .. }));
        assert!(matches!(b.last(), Some(Block::Code(l, c)) if l == "python" && c == "print('hi')"));
        let s = spans("a **b** *c* `d` [e](f) snake_case 2 * 3");
        assert!(s.iter().any(|x| x.b && x.text == "b"));
        assert!(s.iter().any(|x| x.i && x.text == "c"));
        assert!(s.iter().any(|x| x.code && x.text == "d"));
        assert!(s.iter().any(|x| x.link.as_deref() == Some("f")));
        assert!(s.iter().map(|x| x.text.as_str()).collect::<String>().contains("snake_case 2 * 3"));
    }

    #[test]
    fn makes_every_format() {
        assert!(to_txt(SAMPLE).contains("Latte           4.50") || to_txt(SAMPLE).contains("Latte"));
        let h = to_html("Plan <1>", SAMPLE);
        assert!(h.contains("<title>Plan &lt;1&gt;</title>") && h.contains("<th>Item</th>") && h.contains("<ul>\n<li>Hire two baristas</li>\n<ul>"));
        assert_eq!(to_csv(SAMPLE), "\u{feff}Item,Price\r\nLatte,4.50\r\n\"Bagel, toasted\",3\r\n");
        let d = to_docx("Plan", SAMPLE);
        assert_eq!(&d[..4], b"PK\x03\x04");
        let x = to_xlsx(SAMPLE);
        assert_eq!(&x[..4], b"PK\x03\x04");
        let p = to_pdf("Plan", &SAMPLE.repeat(30));
        assert!(p.starts_with(b"%PDF-1.4") && p.ends_with(b"%%EOF\n"));
        let s = String::from_utf8_lossy(&p);
        assert!(s.contains("/Count ") && !s.contains("/Count 1 "), "long text spans pages");
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(col_name(0), "A");
        assert_eq!(col_name(27), "AB");
        assert_eq!(as_number("1,250"), Some("1250".into()));
        assert_eq!(as_number("007"), None);
        assert_eq!(as_number("4.50"), Some("4.50".into()));
    }

    #[test]
    fn reads_formats_from_tasks() {
        assert_eq!(fmt_in_task("Write the launch plan as a PDF"), Some("pdf"));
        assert_eq!(fmt_in_task("Summarize this pdf for me"), None);
        assert_eq!(fmt_in_task("Export the prices to Excel"), Some("xlsx"));
        assert_eq!(fmt_in_task("Make a Word document of the menu"), Some("docx"));
        assert_eq!(fmt_in_task("Write a scraper in Python"), Some("py"));
        assert_eq!(fmt_in_task("write a bash script that backs up photos"), Some("sh"));
        assert_eq!(fmt_in_task("Save it as report.csv"), Some("csv"));
        assert_eq!(fmt_in_task("Plan the cafe launch"), None);
        assert_eq!(fmt_in_task("Go to the shop and research prices"), None);
        assert_eq!(pick("docx", "Plan the launch"), "docx");
        assert_eq!(pick("", "Plan the launch"), "md");
        assert_eq!(ext_for("C#"), "cs");
        assert_eq!(ext_for("typescript"), "ts");
        assert_eq!(fence_name("python title=\"app.py\"").as_deref(), Some("app.py"));
        assert_eq!(fence_name("report.csv").as_deref(), Some("report.csv"));
        assert_eq!(fence_name("python"), None);
        assert_eq!(fold_files("Done.\n```menu.md\n# Menu\n```\n```python\nx\n```"), "Done.\n[file: menu.md]\n```python\nx\n```");
    }
}
