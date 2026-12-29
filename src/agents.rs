use crate::model::{self, Model};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

#[derive(Clone)]
pub struct Api {
    pub url: String,
    pub model: String,
    pub key: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(default)]
pub struct Order {
    pub brief: String,
    pub models: Vec<String>,
}

const CHAT: &str = "You are Studify, an assistant that designs sets of stud-style Roblox models (cube pets and voxel props). \
Chat naturally, in the user's language, briefly. When the user asks you to create or redo models, end your reply with a block:\n\
```studify\n{\"brief\":\"theme, palette and style rules every model must follow\",\"models\":[\"one short description per model\"]}\n```\n\
List exactly as many models as asked, all distinct (at most 100). Without a creation request, do not add the block.";

const BUILDER: &str = "Design ONE model. Reply with JSON only.\n\
For an animal or creature pet: {\"name\":str,\"kind\":\"pet\",\"body\":\"#rrggbb\",\"accent\":\"#rrggbb\",\"belly\":\"#rrggbb\",\"eye_color\":\"#rrggbb\",\
\"ears\":\"none|bunny|pointed|round|floppy\",\"horns\":\"none|small|big\",\"wings\":\"none|small|big\",\"tail\":\"none|stub|long|fox|nine\",\
\"crest\":\"none|spikes|crown|flower\",\"eyes\":\"cute|fierce\",\"mouth\":\"cat|fangs|beak\",\"cheeks\":bool,\"eye_patches\":bool,\"collar\":bool,\"parts\":[]}\n\
Choose features that make the animal recognisable in one second. Bright saturated colours, strong contrast between body and accent. \
Common pets are simple; rare ones get horns, wings, crest, collar.\n\
Pet body spans x -2..2, y 1..4.8, z -1.9..1.9 (front is +z); \"parts\" may add a few extra boxes.\n\
For anything else: {\"name\":str,\"kind\":\"object\",\"parts\":[{\"pos\":[x,y,z],\"size\":[w,h,d],\"color\":\"#rrggbb\"}]} \
with y up, ground at y=0, pos = minimum corner, 10 to 60 chunky boxes, recognisable silhouette, front facing +z.";

/// Speaks "OpenAI", which is what everyone speaks now, Ollama included.
fn chat(api: &Api, messages: &[Value]) -> Result<String, String> {
    let url = format!("{}/chat/completions", api.url.trim().trim_end_matches('/'));
    let mut req = ureq::post(&url).timeout(Duration::from_secs(300));
    if !api.key.is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", api.key.trim()));
    }
    let body = json!({ "model": api.model.trim(), "messages": messages });
    let reply: Value = req.send_json(body).map_err(|e| match e {
        ureq::Error::Status(code, r) => format!("HTTP {code}: {}", r.into_string().unwrap_or_default().chars().take(200).collect::<String>()),
        e => e.to_string(),
    })?.into_json().map_err(|e| e.to_string())?;
    reply["choices"][0]["message"]["content"].as_str().map(str::to_owned).ok_or_else(|| "empty reply".into())
}

fn message(role: &str, content: &str) -> Value {
    json!({ "role": role, "content": content })
}

/// Separates the small talk from the shopping list.
pub fn split_order(reply: &str) -> (String, Option<Order>) {
    let Some(start) = reply.find("```studify") else { return (reply.trim().into(), None) };
    let order = model::json_span(&reply[start..]).and_then(|j| serde_json::from_str::<Order>(j).ok());
    let order = order.map(|mut o| {
        o.models.truncate(100);
        o
    });
    (reply[..start].trim().into(), order.filter(|o| !o.models.is_empty()))
}

pub fn talk(api: &Api, history: &[(bool, String)]) -> Result<String, String> {
    let mut messages = vec![message("system", CHAT)];
    messages.extend(history.iter().map(|(user, text)| message(if *user { "user" } else { "assistant" }, text)));
    chat(api, &messages)
}

/// Small models love to chat instead of sending JSON. They get one second chance, not three.
fn build_one(api: &Api, brief: &str, idea: &str) -> Result<Model, String> {
    let mut messages = vec![message("system", BUILDER), message("user", &format!("Set brief: {brief}\nBuild: {idea}"))];
    let reply = chat(api, &messages)?;
    model::parse(&reply).or_else(|e| {
        messages.push(message("assistant", &reply));
        messages.push(message("user", &format!("Your reply was rejected: {e}. Send corrected JSON only.")));
        model::parse(&chat(api, &messages)?)
    })
}

/// Blocks for a while, so keep it off the UI thread unless you enjoy frozen windows.
pub fn build_all(api: &Api, order: &Order, workers: usize, stop: &AtomicBool, on_result: impl Fn(Result<Model, String>) + Sync) {
    let queue = Mutex::new(order.models.iter().rev().collect::<Vec<_>>());
    std::thread::scope(|s| {
        for _ in 0..workers.clamp(1, 16) {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let Some(idea) = queue.lock().unwrap().pop() else { break };
                    on_result(build_one(api, &order.brief, idea).map_err(|e| format!("{idea}: {e}")));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    #[test]
    fn chat_then_subagents_against_a_fake_server() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api = Api { url: format!("http://{}/v1", listener.local_addr().unwrap()), model: "m".into(), key: String::new() };
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (mut line, mut length) = (String::new(), 0);
                while reader.read_line(&mut line).unwrap() > 2 {
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = v.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let body = String::from_utf8_lossy(&body);
                let content = if body.contains("You are Studify") {
                    "Sure!\n```studify\n{\"brief\":\"sea\",\"models\":[\"crab\",\"eel\"]}\n```"
                } else if !body.contains("Your reply was rejected") {
                    "sorry" // the fake model is rude on purpose, so the retry gets tested
                } else {
                    "{\"name\":\"x\",\"kind\":\"pet\"}"
                };
                let reply = json!({"choices":[{"message":{"content":content}}]}).to_string();
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            }
        });
        let (text, order) = split_order(&talk(&api, &[(true, "2 sea pets".into())]).unwrap());
        assert_eq!(text, "Sure!");
        let built = Mutex::new(0);
        build_all(&api, &order.unwrap(), 4, &AtomicBool::new(false), |r| {
            r.unwrap();
            *built.lock().unwrap() += 1;
        });
        assert_eq!(*built.lock().unwrap(), 2);
        assert!(split_order("just chatting").1.is_none());
    }
}
