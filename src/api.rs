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
}

pub fn spawn(req: Req, tx: Sender<Ev>, ctx: eframe::egui::Context) {
    std::thread::spawn(move || {
        let result = match req.demo.clone() {
            Some(t) => demo(&req, &t, &tx, &ctx),
            None if req.provider == "anthropic" => call(&req, &tx, &ctx),
            None => call_compat(&req, &tx, &ctx),
        };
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
