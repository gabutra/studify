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
                let result = chat(&api, BUILDER, &user).and_then(|r| model::parse(&r));
                on_result(result.map_err(|e| format!("{idea}: {e}")));
            });
        }
    });
}
