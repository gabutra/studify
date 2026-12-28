use crate::model::Model;

/// Isometric view, one ray per pixel on the CPU. Returns RGBA.
// shortcut: tests every part for every pixel; add per-part screen bounds if previews get slow.
pub fn render(model: &Model, size: usize) -> Vec<u8> {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for p in &model.parts {
        for a in 0..3 {
            lo[a] = lo[a].min(p.pos[a]);
            hi[a] = hi[a].max(p.pos[a] + p.size[a]);
        }
    }
    let center = [0, 1, 2].map(|a| (lo[a] + hi[a]) / 2.0);
    let radius = (0..3).map(|a| (hi[a] - lo[a]).powi(2)).sum::<f32>().sqrt() / 2.0;
    let right = [0.7071, 0.0, -0.7071];
    let up = [-0.4082, 0.8165, -0.4082];
    let mut out = vec![0u8; size * size * 4];
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let sx = ((i % size) as f32 / size as f32 - 0.5) * 2.0 * radius;
        let sy = (0.5 - (i / size) as f32 / size as f32) * 2.0 * radius;
        // the camera sits far along (1,1,1) and looks along -(1,1,1)
        let o = [0, 1, 2].map(|a| center[a] + right[a] * sx + up[a] * sy + 1000.0);
        let mut best: Option<(f32, usize, [u8; 3])> = None;
        for p in &model.parts {
            let mut near = f32::MIN;
            let mut far = f32::MAX;
            let mut face = 0;
            for a in 0..3 {
                let enter = o[a] - (p.pos[a] + p.size[a]);
                if enter > near {
                    near = enter;
                    face = a;
                }
                far = far.min(o[a] - p.pos[a]);
            }
            if near < far && best.map_or(true, |b| near < b.0) {
                best = Some((near, face, p.color));
            }
        }
        let Some((t, face, color)) = best else { continue };
        let mut light = [0.75, 1.0, 0.6][face];
        if face == 1 {
            let dx = (o[0] - t).rem_euclid(1.0) - 0.5;
            let dz = (o[2] - t).rem_euclid(1.0) - 0.5;
            let d = dx.hypot(dz);
            if d < 0.3 {
                light = if d > 0.22 { 0.8 } else { 1.12 };
            }
        }
        for c in 0..3 {
            px[c] = (color[c] as f32 * light).min(255.0) as u8;
        }
        px[3] = 255;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Part;

    #[test]
    fn a_cube_fills_the_middle_and_not_the_corner() {
        let m = Model { name: "c".into(), parts: vec![Part { pos: [0.0; 3], size: [2.0; 3], color: [200, 0, 0] }] };
        let px = render(&m, 64);
        assert_eq!(px[(32 * 64 + 32) * 4 + 3], 255);
        assert_eq!(px[3], 0);
    }
}
