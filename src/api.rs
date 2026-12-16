//! Model calls over raw HTTPS with SSE streaming: the Claude Messages API (Rust has no official
//! Anthropic SDK), plus the OpenAI-style chat API that OpenAI, Gemini, xAI and Ollama all accept.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Outcome {
    pub text: String,
    pub sources: Vec<(String, String)>,
    pub demo: bool,
}

pub enum Ev {
    Text { run: u64, text: String },
    Done { run: u64, result: Result<Outcome, String> },
    Models { provider: String, result: Result<Vec<String>, String> },
}

pub struct Req {
    pub run: u64,
    /// Provider key; "anthropic" uses the Messages API, the rest the OpenAI-style API.
    pub provider: String,
    /// OpenAI-style base URL, for providers other than Anthropic.
    pub base: String,
    pub key: String,
    pub model: String,
    pub effort: String,
    pub system: String,
    /// (is_user, text), oldest first, ending on a user turn.
    pub messages: Vec<(bool, String)>,
    pub web: bool,
    pub cancel: Arc<AtomicBool>,
    /// Text streamed instead of calling Claude (no API key).
    pub demo: Option<String>,
    /// Command-line tool for subscription providers (Claude Code, Codex, Gemini CLI).
    pub cli: Option<std::path::PathBuf>,
    /// The second brain and what to look up in it.
    pub brain: Option<(Arc<crate::data::Brain>, String)>,
    /// The office's project folder: command-line tools run there so they can read it.
    pub workdir: Option<std::path::PathBuf>,
}

pub fn spawn(mut req: Req, tx: Sender<Ev>, ctx: eframe::egui::Context) {
    std::thread::spawn(move || {
        // look up the most relevant notes in the second brain and hand them to the agent
        let mut notes: Vec<(String, String)> = vec![];
        if let Some((b, q)) = req.brain.take() {
            let hits = crate::data::search_brain(&b, &q, 5, 7000);
            if !hits.is_empty() {
                req.system.push_str("\nThese notes come from the user's second brain, their own knowledge base. Use them where they help, prefer them over guesses, and name the note when you rely on one:\n");
                for h in &hits {
                    req.system.push_str(&format!("\n<note title=\"{}\">\n{}\n</note>\n", h.title, h.snippet));
                    notes.push((format!("note:{}", h.path.display()), h.title.clone()));
                }
            }
        }
        let result = match req.demo.clone() {
            Some(t) => demo(&req, &t, &tx, &ctx),
            None if req.cli.is_some() => call_cli(&req, &tx, &ctx),
            None if req.provider == "anthropic" => call(&req, &tx, &ctx),
            None => call_compat(&req, &tx, &ctx),
        };
        let result = result.map(|mut o| {
            o.sources.extend(notes);
            o
        });
        let _ = tx.send(Ev::Done { run: req.run, result });
        ctx.request_repaint();
    });
}

fn demo(req: &Req, t: &str, tx: &Sender<Ev>, ctx: &eframe::egui::Context) -> Result<Outcome, String> {
    std::thread::sleep(Duration::from_millis(1800));
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if req.cancel.load(Ordering::Relaxed) {
            return Err("Stopped.".into());
        }
        i = (i + 6).min(chars.len());
        let _ = tx.send(Ev::Text { run: req.run, text: chars[..i].iter().collect() });
        ctx.request_repaint();
        std::thread::sleep(Duration::from_millis(45));
    }
    Ok(Outcome { text: t.to_string(), sources: vec![], demo: true })
}

/// `ANTHROPIC_BASE_URL` overrides the API host, as in Anthropic's SDKs.
fn base_url() -> String {
    std::env::var("ANTHROPIC_BASE_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .unwrap_or_else(|| "https://api.anthropic.com".into())
}

/// Models that accept the server-side refusal fallback in its "default" form.
fn supports_fallback(model: &str) -> bool {
    matches!(model, "claude-opus-5-5" | "claude-sonnet-5-5" | "claude-fable-5-2" | "claude-fable-5-1" | "claude-opus-5")
}

fn call(req: &Req, tx: &Sender<Ev>, ctx: &eframe::egui::Context) -> Result<Outcome, String> {
    let messages: Vec<Value> = req
        .messages
        .iter()
        .map(|(u, t)| json!({"role": if *u {"user"} else {"assistant"}, "content": t}))
        .collect();
    let mut body = json!({
        "model": req.model,
        "max_tokens": 64000,
        "stream": true,
        "system": req.system,
        "messages": messages,
        "thinking": {"type": "adaptive"},
        "output_config": {"effort": req.effort},
    });
    let fallback = supports_fallback(&req.model);
    if fallback {
        body["fallbacks"] = json!("default");
    }
    if req.web {
        body["tools"] = json!([{"type": "web_search_20260318", "name": "web_search", "max_uses": 5}]);
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(600))
        .build();
    let mut rq = agent
        .post(&format!("{}/v1/messages", base_url()))
        .set("x-api-key", &req.key)
        .set("anthropic-version", "2026-10-21")
        .set("content-type", "application/json");
    if fallback {
        rq = rq.set("anthropic-beta", "server-side-fallback-2026-07-01");
    }
    let resp = match rq.send_json(body) {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => {
            let t = r.into_string().unwrap_or_default();
            let msg = serde_json::from_str::<Value>(&t)
                .ok()
                .and_then(|v| v["error"]["message"].as_str().map(String::from))
                .unwrap_or(t);
            return Err(match code {
                401 => "The API key was rejected. Check it in Settings.".into(),
                429 => format!("Rate limited: {msg}"),
                _ => format!("API error {code}: {msg}"),
            });
        }
        Err(e) => return Err(format!("Network error: {e}")),
    };

    let mut text = String::new();
    let mut sources: Vec<(String, String)> = vec![];
    let mut stop: Option<String> = None;
    let mut last = Instant::now();
    for line in BufReader::new(resp.into_reader()).lines() {
        if req.cancel.load(Ordering::Relaxed) {
            return Err("Stopped.".into());
        }
        let line = line.map_err(|e| format!("Connection lost: {e}"))?;
        let Some(data) = line.strip_prefix("data:") else { continue };
        let Ok(v) = serde_json::from_str::<Value>(data.trim()) else { continue };
        match v["type"].as_str() {
            Some("content_block_start") => {
                let cb = &v["content_block"];
                if cb["type"] == "web_search_tool_result" {
                    if let Some(arr) = cb["content"].as_array() {
                        for r in arr {
                            if let Some(u) = r["url"].as_str().filter(|u| u.starts_with("http")) {
                                if !sources.iter().any(|(x, _)| x == u) && sources.len() < 8 {
                                    sources.push((u.to_string(), r["title"].as_str().unwrap_or(u).to_string()));
                                }
                            }
                        }
                    }
                } else if cb["type"] == "text" && !text.is_empty() && !text.ends_with('\n') {
                    text.push(' ');
                }
            }
            Some("content_block_delta") if v["delta"]["type"] == "text_delta" => {
                text.push_str(v["delta"]["text"].as_str().unwrap_or(""));
                if last.elapsed() > Duration::from_millis(60) {
                    last = Instant::now();
                    let _ = tx.send(Ev::Text { run: req.run, text: text.clone() });
                    ctx.request_repaint();
                }
            }
            Some("message_delta") => {
                if let Some(s) = v["delta"]["stop_reason"].as_str() {
                    stop = Some(s.to_string());
                }
            }
            Some("error") => {
                return Err(format!("API error: {}", v["error"]["message"].as_str().unwrap_or("unknown")));
            }
            _ => {}
        }
    }
    match stop.as_deref() {
        Some("refusal") if text.trim().is_empty() => return Err("Claude declined this request.".into()),
        Some("refusal") => text.push_str("\n\n(Claude stopped partway and declined to continue.)"),
        Some("max_tokens") => text.push_str("\n\n(The reply hit the length limit.)"),
        Some("pause_turn") => text.push_str("\n\n(Paused during web search. Run again to continue.)"),
        _ => {}
    }
    let _ = tx.send(Ev::Text { run: req.run, text: text.clone() });
    Ok(Outcome { text, sources, demo: false })
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(600)).build()
}

fn status_error(name: &str, code: u16, r: ureq::Response) -> String {
    let t = r.into_string().unwrap_or_default();
    let v = serde_json::from_str::<Value>(&t).ok();
    // OpenAI-style APIs nest the message; Gemini sometimes sends a list
    let msg = v
        .as_ref()
        .and_then(|v| v["error"]["message"].as_str().or(v[0]["error"]["message"].as_str()).or(v["error"].as_str()).map(String::from))
        .unwrap_or(t);
    match code {
        401 | 403 => format!("{name} rejected the API key. Check it in Settings. ({msg})"),
        404 => format!("{name} doesn't know this model. Pick another in the agent's settings. ({msg})"),
        429 => format!("{name} rate limit: {msg}"),
        _ => format!("{name} error {code}: {msg}"),
    }
}

/// OpenAI-style streaming chat completion (OpenAI, Gemini, xAI, Ollama).
fn call_compat(req: &Req, tx: &Sender<Ev>, ctx: &eframe::egui::Context) -> Result<Outcome, String> {
    let name = crate::data::provider(&req.provider).short;
    let mut messages = vec![json!({"role": "system", "content": req.system})];
    messages.extend(req.messages.iter().map(|(u, t)| json!({"role": if *u {"user"} else {"assistant"}, "content": t})));
    let body = json!({"model": req.model, "stream": true, "messages": messages});
    let mut rq = agent().post(&format!("{}/chat/completions", req.base.trim_end_matches('/'))).set("content-type", "application/json");
    if !req.key.is_empty() {
        rq = rq.set("authorization", &format!("Bearer {}", req.key));
    }
    let resp = match rq.send_json(body) {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => return Err(status_error(name, code, r)),
        Err(e) if req.provider == "ollama" => return Err(format!("Can't reach Ollama at {}. Is it running? ({e})", req.base)),
        Err(e) => return Err(format!("Network error: {e}")),
    };
    let mut text = String::new();
    let mut finish: Option<String> = None;
    let mut last = Instant::now();
    for line in BufReader::new(resp.into_reader()).lines() {
        if req.cancel.load(Ordering::Relaxed) {
            return Err("Stopped.".into());
        }
        let line = line.map_err(|e| format!("Connection lost: {e}"))?;
        let Some(data) = line.strip_prefix("data:") else { continue };
        let data = data.trim();
        if data == "[DONE]" {
            break;
        }
        let Ok(v) = serde_json::from_str::<Value>(data) else { continue };
        if let Some(m) = v["error"]["message"].as_str() {
            return Err(format!("{name} error: {m}"));
        }
        let c = &v["choices"][0];
        if let Some(t) = c["delta"]["content"].as_str() {
            text.push_str(t);
            if last.elapsed() > Duration::from_millis(60) {
                last = Instant::now();
                let _ = tx.send(Ev::Text { run: req.run, text: text.clone() });
                ctx.request_repaint();
            }
        }
        if let Some(f) = c["finish_reason"].as_str() {
            finish = Some(f.to_string());
        }
    }
    match finish.as_deref() {
        Some("length") => text.push_str("\n\n(The reply hit the length limit.)"),
        Some("content_filter") if text.trim().is_empty() => return Err(format!("{name} declined this request.")),
        _ => {}
    }
    if text.trim().is_empty() {
        return Err(format!("{name} sent an empty reply."));
    }
    let _ = tx.send(Ev::Text { run: req.run, text: text.clone() });
    Ok(Outcome { text, sources: vec![], demo: false })
}

/// Asks an OpenAI-style provider which models it offers, in the background.
pub fn list_models(provider: String, base: String, key: String, tx: Sender<Ev>, ctx: eframe::egui::Context) {
    std::thread::spawn(move || {
        let name = crate::data::provider(&provider).short;
        let mut rq = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build().get(&format!("{}/models", base.trim_end_matches('/')));
        if !key.is_empty() {
            rq = rq.set("authorization", &format!("Bearer {key}"));
        }
        let result = match rq.call() {
            Ok(r) => r
                .into_json::<Value>()
                .map_err(|e| format!("Unexpected reply from {name}: {e}"))
                .map(|v| {
                    // drop models that can't chat: embeddings, speech, images, moderation
                    let skip = ["embed", "tts", "whisper", "dall-e", "moderation", "audio", "realtime", "transcribe", "image", "aqa", "imagen", "veo"];
                    let mut ids: Vec<String> = v["data"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|m| m["id"].as_str()).map(|id| id.trim_start_matches("models/").to_string()).collect())
                        .unwrap_or_default();
                    ids.retain(|id| !skip.iter().any(|s| id.to_lowercase().contains(s)));
                    ids.sort();
                    ids.dedup();
                    ids
                }),
            Err(ureq::Error::Status(code, r)) => Err(status_error(name, code, r)),
            Err(e) if provider == "ollama" => Err(format!("Can't reach Ollama at {base}. Is it running? ({e})")),
            Err(e) => Err(format!("Network error: {e}")),
        };
        let _ = tx.send(Ev::Models { provider, result });
        ctx.request_repaint();
    });
}

/// Puts the instructions and the conversation into one prompt, since the command-line
/// tools take a single message.
fn cli_prompt(req: &Req) -> String {
    let mut p = format!("{}\n\n", req.system.trim());
    if req.messages.len() > 1 {
        p.push_str("Conversation so far:\n\n");
        for (u, t) in &req.messages[..req.messages.len() - 1] {
            p.push_str(if *u { "User: " } else { "You: " });
            p.push_str(t.trim());
            p.push_str("\n\n");
        }
        p.push_str("Reply to the user's latest message:\n\n");
    }
    if let Some((_, t)) = req.messages.last() {
        p.push_str(t.trim());
    }
    p
}

/// Runs Claude Code, the Codex CLI or the Gemini CLI, which use the subscription you
/// signed in with. The prompt goes in on stdin; the reply comes back on stdout.
fn call_cli(req: &Req, tx: &Sender<Ev>, ctx: &eframe::egui::Context) -> Result<Outcome, String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    let prov = crate::data::provider(&req.provider);
    let name = prov.short;
    let exe = req.cli.clone().unwrap_or_default();
    let dir = crate::data::cli_workdir();
    let last_file = dir.join(format!("codex-reply-{}.txt", req.run));
    let model = req.model.trim();
    let mut cmd = Command::new(&exe);
    match prov.key {
        "claude-code" => {
            cmd.args(["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages"]);
            // agents only write text: ask-first mode, with editing and shell tools turned off
            cmd.args(["--permission-mode", "default", "--disallowedTools", "Bash,Edit,Write,NotebookEdit"]);
            if !model.is_empty() {
                cmd.args(["--model", model]);
            }
        }
        "codex" => {
            cmd.args(["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--color", "never", "--output-last-message"]);
            cmd.arg(&last_file);
            if !model.is_empty() {
                cmd.args(["-m", model]);
            }
            cmd.arg("-");
        }
        _ => {
            if !model.is_empty() {
                cmd.args(["-m", model]);
            }
        }
    }
    let cwd = req.workdir.clone().filter(|w| w.is_dir()).unwrap_or_else(|| dir.clone());
    cmd.current_dir(&cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    let mut child = cmd.spawn().map_err(|e| format!("Couldn't start {name} ({}): {e}", exe.display()))?;
    let prompt = cli_prompt(req);
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    std::thread::spawn(move || {
        let _ = stdin.write_all(prompt.as_bytes());
    });
    let mut err_pipe = child.stderr.take().ok_or("no stderr")?;
    let err_thread = std::thread::spawn(move || {
        let mut e = String::new();
        let _ = err_pipe.read_to_string(&mut e);
        e
    });
    let out = child.stdout.take().ok_or("no stdout")?;
    let (ltx, lrx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines() {
            let Ok(line) = line else { break };
            if ltx.send(line).is_err() {
                break;
            }
        }
    });

    let mut text = String::new();
    let mut result: Option<String> = None;
    let mut failure: Option<String> = None;
    let mut last = Instant::now();
    loop {
        if req.cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&last_file);
            return Err("Stopped.".into());
        }
        let line = match lrx.recv_timeout(Duration::from_millis(200)) {
            Ok(l) => l,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        };
        if prov.key == "claude-code" {
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            match v["type"].as_str() {
                Some("stream_event") => {
                    let e = &v["event"];
                    if e["type"] == "content_block_delta" && e["delta"]["type"] == "text_delta" {
                        text.push_str(e["delta"]["text"].as_str().unwrap_or(""));
                    } else if e["type"] == "content_block_start" && e["content_block"]["type"] == "text" && !text.is_empty() && !text.ends_with('\n') {
                        text.push_str("\n\n");
                    }
                }
                Some("result") => {
                    let r = v["result"].as_str().unwrap_or("").to_string();
                    if v["is_error"].as_bool().unwrap_or(false) {
                        failure = Some(if r.is_empty() { v["subtype"].as_str().unwrap_or("unknown error").to_string() } else { r });
                    } else {
                        result = Some(r);
                    }
                }
                _ => continue,
            }
        } else {
            text.push_str(&line);
            text.push('\n');
        }
        if last.elapsed() > Duration::from_millis(80) && !text.trim().is_empty() {
            last = Instant::now();
            let _ = tx.send(Ev::Text { run: req.run, text: text.trim_end().to_string() });
            ctx.request_repaint();
        }
    }
    let status = child.wait().map_err(|e| format!("{name} stopped unexpectedly: {e}"))?;
    let stderr = err_thread.join().unwrap_or_default();
    if prov.key == "codex" {
        if let Ok(t) = std::fs::read_to_string(&last_file) {
            if !t.trim().is_empty() {
                result = Some(t);
            }
        }
        let _ = std::fs::remove_file(&last_file);
    }
    let signin = match prov.key {
        "claude-code" => "Run \"claude\" once in a terminal and sign in with your Claude account.",
        "codex" => "Run \"codex\" once in a terminal and choose Sign in with ChatGPT.",
        _ => "Run \"gemini\" once in a terminal and choose Sign in with Google.",
    };
    if let Some(f) = failure {
        return Err(format!("{name}: {f}"));
    }
    let text = result.filter(|r| !r.trim().is_empty()).unwrap_or(text).trim().to_string();
    if !status.success() || text.is_empty() {
        let tail: String = stderr.trim().chars().rev().take(500).collect::<Vec<_>>().into_iter().rev().collect();
        let why = if tail.is_empty() { format!("it exited with {status}") } else { tail };
        return Err(format!("{name} didn't reply: {why}\n\nIf you haven't signed in yet: {signin}"));
    }
    let _ = tx.send(Ev::Text { run: req.run, text: text.clone() });
    Ok(Outcome { text, sources: vec![], demo: false })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Writes a stand-in for a command-line tool that prints what the real one would.
    fn fake(dir: &std::path::Path, name: &str, body: &str) -> std::path::PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    fn run(provider: &str, exe: std::path::PathBuf, model: &str) -> Result<Outcome, String> {
        let (tx, _rx) = std::sync::mpsc::channel();
        let req = Req {
            run: 7,
            provider: provider.into(),
            base: String::new(),
            key: String::new(),
            model: model.into(),
            effort: "medium".into(),
            system: "You are Zoe, a researcher.".into(),
            messages: vec![(true, "Hi".into()), (false, "Hello!".into()), (true, "Name three planets".into())],
            web: false,
            cancel: Arc::new(AtomicBool::new(false)),
            demo: None,
            cli: Some(exe),
            brain: None,
            workdir: None,
        };
        call_cli(&req, &tx, &eframe::egui::Context::default())
    }

    #[test]
    fn runs_subscription_tools() {
        let _guard = crate::data::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("as-cli-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Claude Code: stream-json events, then a result line; the prompt must arrive on stdin
        let claude = fake(&dir, "claude", r#"
cat > "$0.in"
grep -q "Name three planets" "$0.in" || exit 3
grep -q "You are Zoe" "$0.in" || exit 4
[ "$1" = "-p" ] || exit 5
echo '{"type":"system","subtype":"init"}'
echo '{"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"text"}}}'
echo '{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Mercury, "}}}'
echo '{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Venus, Earth"}}}'
echo '{"type":"result","subtype":"success","is_error":false,"result":"Mercury, Venus, Earth"}'"#);
        assert_eq!(run("claude-code", claude.clone(), "claude-opus-5-5").unwrap().text, "Mercury, Venus, Earth");
        // Codex: progress on stdout, final reply in the --output-last-message file
        let codex = fake(&dir, "codex", r#"
cat > /dev/null
while [ $# -gt 0 ]; do [ "$1" = "--output-last-message" ] && out="$2"; shift; done
echo "thinking..."
printf 'Mars, Jupiter, Saturn' > "$out""#);
        assert_eq!(run("codex", codex, "").unwrap().text, "Mars, Jupiter, Saturn");
        // Gemini CLI: plain text on stdout
        let gemini = fake(&dir, "gemini", "cat > /dev/null\necho 'Uranus, Neptune,'\necho 'Pluto (dwarf)'");
        assert_eq!(run("gemini-cli", gemini, "").unwrap().text, "Uranus, Neptune,\nPluto (dwarf)");
        // not signed in: the error says how to fix it
        let broken = fake(&dir, "gemini2", "cat > /dev/null\necho 'Please sign in' >&2\nexit 1");
        let e = run("gemini-cli", broken, "").err().unwrap();
        assert!(e.contains("Please sign in") && e.contains("Sign in with Google"), "{e}");
        // Claude Code reporting an error result
        let err = fake(&dir, "claude2", "cat > /dev/null\necho '{\"type\":\"result\",\"is_error\":true,\"result\":\"Invalid API key · Please run /login\"}'");
        assert!(run("claude-code", err, "").err().unwrap().contains("Please run /login"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_one_prompt() {
        let req_msgs = vec![(true, "Hi".to_string()), (false, "Hello!".to_string()), (true, "Go".to_string())];
        let req = Req {
            run: 1, provider: "codex".into(), base: String::new(), key: String::new(), model: String::new(), effort: String::new(),
            system: "Rules".into(), messages: req_msgs, web: false, cancel: Arc::new(AtomicBool::new(false)), demo: None, cli: None, brain: None, workdir: None,
        };
        let p = cli_prompt(&req);
        assert!(p.starts_with("Rules\n\nConversation so far:"));
        assert!(p.contains("User: Hi") && p.contains("You: Hello!") && p.ends_with("Go"));
    }
}
