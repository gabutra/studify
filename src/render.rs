//! A tiny software rasterizer. The GPU has the day off.
use crate::geo::{cross, dot, norm, sub, Solid, V};

const SS: usize = 2; // draw twice as big, then shrink: poor man's antialiasing
const STUD: f32 = 0.64;

pub fn render(solids: &[Solid], size: usize) -> Vec<u8> {
    let n = size * SS;
    let (yaw, pitch) = (24f32.to_radians(), 16f32.to_radians());
    let right = [yaw.cos(), 0.0, -yaw.sin()];
    let back = [yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()];
    let up = cross(back, right);
    let view = |p: V| (dot(p, right), dot(p, up), dot(p, back));

    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in solids.iter().flat_map(|s| s.faces.iter().flatten()) {
        let (x, y, _) = view(*p);
        lo = [lo[0].min(x), lo[1].min(y)];
        hi = [hi[0].max(x), hi[1].max(y)];
    }
    let scale = n as f32 * 0.88 / (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1.0);
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let screen = |p: V| {
        let (x, y, z) = view(p);
        [(x - mid[0]) * scale + n as f32 / 2.0, n as f32 / 2.0 - (y - mid[1]) * scale, z]
    };

    let light = norm([-0.35, 0.8, 0.55]);
    let mut color = vec![[0u8; 4]; n * n];
    let mut depth = vec![f32::MIN; n * n];
    for s in solids {
        let count = s.faces.iter().map(Vec::len).sum::<usize>().max(1) as f32;
        let centre = s.faces.iter().flatten().fold([0.0; 3], |a, p| [a[0] + p[0] / count, a[1] + p[1] / count, a[2] + p[2] / count]);
        for f in &s.faces {
            let mut normal = norm(cross(sub(f[1], f[0]), sub(f[2], f[0])));
            if dot(normal, sub(f[0], centre)) < 0.0 {
                normal = [-normal[0], -normal[1], -normal[2]];
            }
            let shade = if s.lit { 0.66 + 0.4 * dot(normal, light).max(0.0) } else { 1.0 };
            // studs follow the two axes the face mostly lies on
            let ax = (0..3).max_by(|&a, &b| normal[a].abs().total_cmp(&normal[b].abs())).unwrap();
            let (ua, va) = [(2, 1), (0, 2), (0, 1)][ax];
            for i in 1..f.len() - 1 {
                let tri = [f[0], f[i], f[i + 1]];
                let p = tri.map(screen);
                let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let x0 = p.iter().map(|v| v[0]).fold(f32::MAX, f32::min).max(0.0) as usize;
                let x1 = p.iter().map(|v| v[0]).fold(0.0, f32::max).ceil().min(n as f32) as usize;
                let y0 = p.iter().map(|v| v[1]).fold(f32::MAX, f32::min).max(0.0) as usize;
                let y1 = p.iter().map(|v| v[1]).fold(0.0, f32::max).ceil().min(n as f32) as usize;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w = |a: [f32; 3], b: [f32; 3]| ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / area;
                        let (w2, w0, w1) = (w(p[0], p[1]), w(p[1], p[2]), w(p[2], p[0]));
                        if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                            continue;
                        }
                        let z = w0 * p[0][2] + w1 * p[1][2] + w2 * p[2][2];
                        let at = y * n + x;
                        if z <= depth[at] {
                            continue;
                        }
                        depth[at] = z;
                        let mut k = shade;
                        if s.studs {
                            let world = |a: usize| w0 * tri[0][a] + w1 * tri[1][a] + w2 * tri[2][a];
                            let fu = (world(ua) / STUD).rem_euclid(1.0);
                            let fv = (world(va) / STUD).rem_euclid(1.0);
                            if (0.22..0.78).contains(&fu) && (0.22..0.78).contains(&fv) {
                                // fake relief: light top-left, shadow bottom-right. Your eyes do the rest.
                                if fv > 0.66 || fu < 0.32 {
                                    k *= 1.09;
                                } else if fv < 0.34 || fu > 0.68 {
                                    k *= 0.88;
                                } else {
                                    k *= 1.03;
                                }
                            }
                        }
                        let c = s.color.map(|c| (c as f32 * k).min(255.0) as u8);
                        color[at] = [c[0], c[1], c[2], 255];
                    }
                }
            }
        }
    }

    // the chunky outline, aka instant cartoon
    let r = (n as f32 / 85.0).round() as i32;
    let body: Vec<bool> = color.iter().map(|c| c[3] != 0).collect();
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let at = (y * n as i32 + x) as usize;
            if !body[at] {
                continue;
            }
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (a, b) = (x + dx, y + dy);
                a < 0 || b < 0 || a >= n as i32 || b >= n as i32 || !body[(b * n as i32 + a) as usize]
            });
            if !edge {
                continue;
            }
            for dy in -r..=r {
                for dx in -r..=r {
                    let (a, b) = (x + dx, y + dy);
                    if dx * dx + dy * dy <= r * r && a >= 0 && b >= 0 && a < n as i32 && b < n as i32 {
                        let o = (b * n as i32 + a) as usize;
                        if !body[o] {
                            color[o] = [22, 14, 22, 255];
                        }
                    }
                }
            }
        }
    }

    let mut out = vec![0u8; size * size * 4];
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let mut sum = [0u32; 4];
        for dy in 0..SS {
            for dx in 0..SS {
                let c = color[(i / size * SS + dy) * n + i % size * SS + dx];
                for k in 0..3 {
                    sum[k] += c[k] as u32 * c[3] as u32 / 255;
                }
                sum[3] += c[3] as u32;
            }
        }
        if sum[3] > 0 {
            for k in 0..3 {
                px[k] = (sum[k] * 255 / sum[3]).min(255) as u8;
            }
            px[3] = (sum[3] / (SS * SS) as u32) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{geo, model};

    #[test]
    fn a_pet_fills_the_middle_and_not_the_corner() {
        let m = model::parse("{\"kind\":\"pet\",\"ears\":\"bunny\",\"wings\":\"big\",\"tail\":\"nine\"}").unwrap();
        let px = render(&geo::build(&m), 96);
        assert_eq!(px[(48 * 96 + 48) * 4 + 3], 255);
        assert_eq!(px[3], 0);
    }
}
