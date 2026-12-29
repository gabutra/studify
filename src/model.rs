use serde::{Deserialize, Serialize};

/// `pos` is the minimum corner, not the center. Units are studs, y is up.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Part {
    pub pos: [f32; 3],
    pub size: [f32; 3],
    pub color: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Model {
    pub name: String,
    /// "pet" gets the kit, anything else is stacked from `parts`
    pub kind: String,
    pub body: String,
    pub accent: String,
    pub belly: String,
    pub eye_color: String,
    pub ears: String,
    pub horns: String,
    pub wings: String,
    pub tail: String,
    pub crest: String,
    pub eyes: String,
    pub mouth: String,
    pub cheeks: bool,
    pub eye_patches: bool,
    pub collar: bool,
    pub parts: Vec<Part>,
}

pub fn hex(s: &str, fallback: [u8; 3]) -> [u8; 3] {
    let s = s.trim_start_matches('#');
    match u32::from_str_radix(s, 16) {
        Ok(v) if s.len() == 6 => [(v >> 16) as u8, (v >> 8) as u8, v as u8],
        _ => fallback,
    }
}

/// LLMs can't resist adding "Sure! Here's your JSON". Keep only the braces.
pub fn json_span(text: &str) -> Option<&str> {
    let (a, b) = (text.find('{')?, text.rfind('}')?);
    (a < b).then(|| &text[a..=b])
}

pub fn parse(text: &str) -> Result<Model, String> {
    let json = json_span(text).ok_or("no JSON in the reply")?;
    let m: Model = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if m.kind != "pet" && m.parts.is_empty() {
        return Err("an object needs parts".into());
    }
    let ok = |p: &Part| p.pos.iter().all(|v| v.abs() <= 60.0) && p.size.iter().all(|v| *v > 0.0 && *v <= 60.0);
    if m.parts.len() > 200 || !m.parts.iter().all(ok) {
        return Err("too many parts, or a part out of range".into());
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_replies_and_rejects_bad_ones() {
        assert!(parse("```json\n{\"name\":\"a\",\"kind\":\"pet\",\"body\":\"#ff0000\"}\n```").is_ok());
        assert!(parse("{\"name\":\"a\",\"kind\":\"object\"}").is_err());
        assert!(parse("{\"parts\":[{\"pos\":[0,0,0],\"size\":[0,1,1],\"color\":\"#000000\"}]}").is_err());
        assert!(parse("sorry").is_err());
        assert_eq!(hex("#0a0b0c", [0; 3]), [10, 11, 12]);
    }
}
