use crate::geo::Solid;

/// These names come from an LLM and end up as file names. Trust, but filter.
pub fn safe_name(name: &str) -> String {
    let s: String = name.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-').take(40).collect();
    if s.trim().is_empty() { "model".into() } else { s.trim().into() }
}

pub fn obj(solids: &[Solid], mtl_file: &str) -> (String, String) {
    let mut obj = format!("mtllib {mtl_file}\n");
    let mut colors: Vec<[u8; 3]> = Vec::new();
    let mut next = 1;
    for (i, s) in solids.iter().enumerate() {
        if !colors.contains(&s.color) {
            colors.push(s.color);
        }
        let [r, g, b] = s.color;
        obj += &format!("o part{i}\nusemtl c{r:02x}{g:02x}{b:02x}\n");
        for f in &s.faces {
            for v in f {
                obj += &format!("v {} {} {}\n", v[0], v[1], v[2]);
            }
            let ids: Vec<String> = (next..next + f.len()).map(|n| n.to_string()).collect();
            obj += &format!("f {}\n", ids.join(" "));
            next += f.len();
        }
    }
    let mtl = colors.iter().map(|&[r, g, b]| {
        format!("newmtl c{r:02x}{g:02x}{b:02x}\nKd {} {} {}\n", r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    });
    (obj, mtl.collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_cannot_escape_and_faces_index_their_vertices() {
        assert_eq!(super::safe_name("../a\"\n)os"), "aos");
        assert_eq!(super::safe_name("!!"), "model");
        let m = crate::model::parse("{\"kind\":\"pet\"}").unwrap();
        let (obj, mtl) = super::obj(&crate::geo::build(&m), "a.mtl");
        let vertices = obj.lines().filter(|l| l.starts_with("v ")).count();
        let last: usize = obj.lines().last().unwrap().rsplit(' ').next().unwrap().parse().unwrap();
        assert_eq!(vertices, last);
        assert!(mtl.contains("newmtl"));
    }
}
