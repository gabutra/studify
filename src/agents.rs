//! One planner call lists the ideas, then worker threads ("subagents") build them.
use crate::model::{self, Model};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone)]
pub struct Api {
    pub url: String,
    pub model: String,
    pub key: String,
}

const BUILDER: &str = "You build toy models out of boxes on a stud grid, y is up, the ground is y=0. \
Reply with JSON only: {\"name\":string,\"parts\":[{\"pos\":[x,y,z],\"size\":[w,h,d],\"color\":[r,g,b]}]}. \
pos is the minimum corner. Use integers, 8 to 60 parts, a recognizable silhouette, eyes facing +z.";

/// Any OpenAI-compatible endpoint: Ollama, LM Studio, llama.cpp, or a hosted API with a key.
fn chat(api: &Api, system: &str, user: &str) -> Result<String, String> {
    let url = format!("{}/chat/completions", api.url.trim_end_matches('/'));
    let mut req = ureq::post(&url).timeout(Duration::from_secs(300));
    if !api.key.is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", api.key));
    }
    let body = serde_json::json!({ "model": api.model, "messages": [
        { "role": "system", "content": system },
        { "role": "user", "content": user },
    ]});
    let reply: serde_json::Value = req.send_json(body).map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    reply["choices"][0]["message"]["content"].as_str().map(str::to_owned).ok_or_else(|| "empty reply".into())
}

/// One retry: the model gets its bad reply and the reason it was refused.
fn build(api: &Api, user: &str) -> Result<Model, String> {
    let reply = chat(api, BUILDER, user)?;
    model::parse(&reply).or_else(|e| {
        let again = format!("{user}\nYour reply was rejected: {e}\nPrevious reply:\n{reply}\nSend corrected JSON only.");
        model::parse(&chat(api, BUILDER, &again)?)
    })
}

/// Blocking: call it off the UI thread. `on_result` runs once per idea.
pub fn run(api: Api, request: String, count: usize, on_result: impl Fn(Result<Model, String>) + Send + Sync) {
    let plan = chat(
        &api,
        "Reply with a JSON array of distinct short model ideas and nothing else.",
        &format!("Request: {request}\nGive exactly {count} ideas."),
    )
    .and_then(|r| serde_json::from_str::<Vec<String>>(model::json_span(&r, '[', ']')?).map_err(|e| e.to_string()));
    let mut ideas = match plan {
        Ok(v) => v,
        Err(e) => return on_result(Err(format!("planner: {e}"))),
    };
    ideas.truncate(count);
    let queue = Arc::new(Mutex::new(ideas));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let Some(idea) = queue.lock().unwrap().pop() else { break };
                let user = format!("Overall request: {request}\nBuild this one: {idea}");
                on_result(build(&api, &user).map_err(|e| format!("{idea}: {e}")));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    #[test]
    fn planner_then_workers_against_a_fake_server() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1", listener.local_addr().unwrap());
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
                let content = if body.contains("distinct short model ideas") {
                    r#"["crab","eel"]"#
                } else if !body.contains("Your reply was rejected") {
                    "sorry" // every first build fails, so the retry must work
                } else {
                    r#"{"name":"x","parts":[{"pos":[0,0,0],"size":[1,1,1],"color":[1,2,3]}]}"#
                };
                let reply = serde_json::json!({"choices":[{"message":{"content":content}}]}).to_string();
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            }
        });
        let built = Mutex::new(0);
        let api = Api { url, model: "m".into(), key: String::new() };
        run(api, "sea".into(), 2, |r| {
            r.unwrap();
            *built.lock().unwrap() += 1;
        });
        assert_eq!(*built.lock().unwrap(), 2);
    }
}
