//! A Luau script to paste in the Roblox Studio command bar.
use crate::model::Model;

/// Names come from an LLM: keep only harmless characters.
pub fn safe_name(name: &str) -> String {
    let s: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-').take(40).collect();
    if s.trim().is_empty() { "model".into() } else { s.trim().into() }
}

pub fn luau(m: &Model) -> String {
    let mut out = format!("local m = Instance.new(\"Model\")\nm.Name = \"{}\"\n", safe_name(&m.name));
    out += "local function part(x, y, z, w, h, d, r, g, b)\n\tlocal p = Instance.new(\"Part\")\n\
\tp.Anchored = true\n\tp.Size = Vector3.new(w, h, d)\n\tp.Position = Vector3.new(x + w / 2, y + h / 2, z + d / 2)\n\
\tp.Color = Color3.fromRGB(r, g, b)\n\tp.TopSurface = Enum.SurfaceType.Studs\n\tp.Parent = m\nend\n";
    for p in &m.parts {
        let ([x, y, z], [w, h, d], [r, g, b]) = (p.pos, p.size, p.color);
        out += &format!("part({x}, {y}, {z}, {w}, {h}, {d}, {r}, {g}, {b})\n");
    }
    out + "m.Parent = workspace\n"
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_cannot_escape() {
        assert_eq!(super::safe_name("../a\"\n)os"), "aos");
        assert_eq!(super::safe_name("!!"), "model");
    }
}
