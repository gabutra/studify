use serde::Deserialize;

/// A box. `pos` is its minimum corner, in studs, y up.
#[derive(Deserialize, Debug, Clone)]
pub struct Part {
    pub pos: [f32; 3],
    pub size: [f32; 3],
    pub color: [u8; 3],
}

#[derive(Deserialize, Debug, Clone)]
pub struct Model {
    pub name: String,
    pub parts: Vec<Part>,
}

/// LLM replies often wrap JSON in prose or code fences: keep the outermost span.
pub fn json_span(text: &str, open: char, close: char) -> Result<&str, String> {
    match (text.find(open), text.rfind(close)) {
        (Some(a), Some(b)) if a < b => Ok(&text[a..=b]),
        _ => Err("no JSON in the reply".into()),
    }
}

pub fn parse(text: &str) -> Result<Model, String> {
    let m: Model = serde_json::from_str(json_span(text, '{', '}')?).map_err(|e| e.to_string())?;
    if m.parts.is_empty() || m.parts.len() > 300 {
        return Err(format!("{} parts (expected 1 to 300)", m.parts.len()));
    }
    let ok = |p: &Part| p.pos.iter().all(|v| v.abs() <= 100.0) && p.size.iter().all(|v| *v > 0.0 && *v <= 100.0);
    if !m.parts.iter().all(ok) {
        return Err("a part is out of range".into());
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fenced_reply_and_rejects_bad_parts() {
        let good = "```json\n{\"name\":\"a\",\"parts\":[{\"pos\":[0,0,0],\"size\":[1,1,1],\"color\":[1,2,3]}]}\n```";
        assert_eq!(parse(good).unwrap().parts.len(), 1);
        assert!(parse(&good.replace("[1,1,1]", "[0,1,1]")).is_err());
        assert!(parse("sorry, no").is_err());
    }
}
