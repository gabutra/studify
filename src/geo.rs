//! The pet kit. The model picks the outfit, this file does the sewing.
use crate::model::{hex, Model};

pub type V = [f32; 3];

pub struct Solid {
    pub faces: Vec<Vec<V>>,
    pub color: [u8; 3],
    pub studs: bool,
    /// false for face stickers: a shaded eyeball looks haunted
    pub lit: bool,
}

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [38, 24, 32];
const PINK: [u8; 3] = [255, 150, 180];
const GOLD: [u8; 3] = [255, 196, 46];

fn solid(faces: Vec<Vec<V>>, color: [u8; 3]) -> Solid {
    Solid { faces, color, studs: true, lit: true }
}

/// A box with its edges sanded down. `c` is how hard we sanded.
fn block(center: V, size: V, c: f32, color: [u8; 3]) -> Solid {
    let h = [size[0] / 2.0, size[1] / 2.0, size[2] / 2.0];
    let c = c.min(h[0]).min(h[1]).min(h[2]) * 0.9;
    // each corner becomes three points, one per face it touches
    let pt = |s: [f32; 3], on: usize| -> V { [0, 1, 2].map(|a| center[a] + s[a] * if a == on { h[a] } else { h[a] - c }) };
    let signs = [-1.0f32, 1.0];
    let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut faces = Vec::new();
    for a in 0..3 {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        for s in signs {
            faces.push(ring.iter().map(|&(i, j)| {
                let mut k = [0.0; 3];
                (k[a], k[u], k[v]) = (s, i, j);
                pt(k, a)
            }).collect());
        }
        for (i, j) in ring {
            let k = |t: f32| {
                let mut k = [0.0; 3];
                (k[a], k[u], k[v]) = (t, i, j);
                k
            };
            faces.push(vec![pt(k(-1.0), u), pt(k(1.0), u), pt(k(1.0), v), pt(k(-1.0), v)]);
        }
    }
    for x in signs {
        for y in signs {
            for z in signs {
                faces.push(vec![pt([x, y, z], 0), pt([x, y, z], 1), pt([x, y, z], 2)]);
            }
        }
    }
    solid(faces, color)
}

fn prism(pts: &[(f32, f32)], z0: f32, z1: f32, color: [u8; 3]) -> Solid {
    let at = |z: f32| pts.iter().map(|&(x, y)| [x, y, z]).collect::<Vec<V>>();
    let mut faces = vec![at(z0), at(z1)];
    for (i, &(x, y)) in pts.iter().enumerate() {
        let (nx, ny) = pts[(i + 1) % pts.len()];
        faces.push(vec![[x, y, z0], [nx, ny, z0], [nx, ny, z1], [x, y, z1]]);
    }
    solid(faces, color)
}

/// Tapered stick from a to b. Horns, tails and spikes are all this stick in disguise.
fn limb(a: V, b: V, wa: f32, wb: f32, color: [u8; 3]) -> Solid {
    let d = norm(sub(b, a));
    let side = norm(cross(d, if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let up = cross(side, d);
    let ring = |p: V, w: f32| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(i, j)| [0, 1, 2].map(|k| p[k] + (side[k] * i + up[k] * j) * w / 2.0))
    };
    let (r0, r1) = (ring(a, wa), ring(b, wb));
    let mut faces = vec![r0.to_vec(), r1.to_vec()];
    for i in 0..4 {
        let n = (i + 1) % 4;
        faces.push(vec![r0[i], r0[n], r1[n], r1[i]]);
    }
    solid(faces, color)
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32, z: f32, color: [u8; 3]) -> Solid {
    let pts: Vec<(f32, f32)> = (0..24)
        .map(|i| {
            let a = i as f32 / 24.0 * std::f32::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect();
    sticker(&pts, z, color)
}

fn sticker(pts: &[(f32, f32)], z: f32, color: [u8; 3]) -> Solid {
    let face = pts.iter().map(|&(x, y)| [x, y, z]).collect();
    Solid { faces: vec![face], color, studs: false, lit: false }
}

fn line(a: (f32, f32), b: (f32, f32), w: f32, z: f32, color: [u8; 3]) -> Solid {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0);
    sticker(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], z, color)
}

pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn pet(m: &Model, out: &mut Vec<Solid>) {
    let body = hex(&m.body, [242, 190, 90]);
    let accent = hex(&m.accent, [150, 80, 40]);
    let belly = hex(&m.belly, WHITE);
    let iris = hex(&m.eye_color, BLACK);
    const F: f32 = 1.9; // where the head ends and the face begins

    out.push(block([0.0, 2.9, 0.0], [4.0, 3.8, 3.8], 0.28, body));
    for x in [-1.25, 1.25] {
        for z in [-1.1, 1.1] {
            out.push(block([x, 0.6, z], [1.1, 1.0, 1.2], 0.18, accent));
        }
    }
    for s in [-1.0f32, 1.0] {
        match m.ears.as_str() {
            "bunny" => {
                out.push(block([s * 1.05, 6.0, 0.0], [1.1, 2.6, 0.8], 0.3, body));
                out.push(sticker(&[(s * 1.05 - 0.28, 5.0), (s * 1.05 + 0.28, 5.0), (s * 1.05 + 0.2, 6.9), (s * 1.05 - 0.2, 6.9)], 0.42, PINK));
            }
            "pointed" => {
                out.push(prism(&[(s * 0.7, 4.7), (s * 1.95, 4.7), (s * 1.95, 5.7), (s * 1.55, 6.5)], -0.5, 0.4, accent));
                out.push(sticker(&[(s * 1.05, 4.85), (s * 1.75, 4.85), (s * 1.6, 5.9)], 0.42, belly));
            }
            "round" => out.push(block([s * 1.55, 5.0, 0.0], [1.25, 1.1, 0.9], 0.4, accent)),
            "floppy" => out.push(block([s * 2.2, 3.7, 0.3], [0.7, 2.3, 1.7], 0.3, accent)),
            _ => {}
        }
        match m.horns.as_str() {
            "small" => out.push(limb([s * 0.9, 4.7, 0.5], [s * 1.2, 5.9, 0.6], 0.7, 0.12, GOLD)),
            "big" => {
                out.push(limb([s * 1.3, 4.6, 0.0], [s * 2.3, 5.8, 0.0], 0.95, 0.7, GOLD));
                out.push(limb([s * 2.3, 5.8, 0.0], [s * 2.0, 7.3, 0.2], 0.7, 0.08, GOLD));
            }
            _ => {}
        }
        let w = match m.wings.as_str() {
            "small" => 0.6,
            "big" => 1.0,
            _ => 0.0,
        };
        if w > 0.0 {
            let p = |x: f32, y: f32| (s * (1.9 + x * w), 3.3 + y * w);
            out.push(prism(&[p(0.0, 0.3), p(1.2, 2.2), p(3.6, 3.0), p(3.0, 1.4), p(3.3, 0.6), p(2.1, 0.5), p(2.0, -0.6), p(0.0, -0.8)], -1.0, -0.7, accent));
        }
    }
    match m.tail.as_str() {
        "stub" => out.push(block([-2.2, 2.0, -1.6], [0.9, 0.9, 0.9], 0.35, belly)),
        "long" => {
            out.push(limb([-1.6, 1.6, -1.7], [-3.0, 2.2, -2.0], 0.8, 0.7, accent));
            out.push(limb([-3.0, 2.2, -2.0], [-2.9, 3.8, -2.0], 0.7, 0.4, accent));
        }
        "fox" => {
            out.push(limb([-1.4, 1.8, -1.7], [-3.0, 3.0, -2.0], 0.8, 1.4, body));
            out.push(limb([-3.0, 3.0, -2.0], [-3.5, 4.6, -2.0], 1.4, 0.15, belly));
        }
        "nine" => {
            for i in 0..9 {
                let a = (i as f32 / 8.0 * 180.0).to_radians();
                let at = |r: f32| [-a.cos() * r, 2.6 + a.sin() * r, -2.0];
                out.push(limb(at(1.0), at(3.6), 0.7, 1.0, body));
                out.push(limb(at(3.6), at(5.0), 1.0, 0.08, accent));
            }
        }
        _ => {}
    }
    match m.crest.as_str() {
        "spikes" => {
            for (x, h) in [(-0.85, 1.1), (0.0, 1.8), (0.85, 1.1)] {
                out.push(limb([x, 4.7, -0.3], [x * 1.3, 4.7 + h, -0.5], 0.8, 0.06, accent));
            }
        }
        "crown" => {
            out.push(block([0.0, 5.0, 0.4], [1.9, 0.45, 1.3], 0.08, GOLD));
            for x in [-0.7, 0.0, 0.7] {
                out.push(limb([x, 5.1, 0.8], [x, 6.0, 0.8], 0.55, 0.08, GOLD));
            }
        }
        "flower" => {
            for (dx, dy) in [(-0.45, 0.0), (0.45, 0.0), (0.0, 0.45), (0.0, -0.3)] {
                out.push(block([1.0 + dx, 5.1 + dy, 1.2], [0.55, 0.55, 0.5], 0.2, PINK));
            }
            out.push(block([1.0, 5.15, 1.5], [0.4, 0.4, 0.3], 0.1, GOLD));
        }
        _ => {}
    }
    if m.collar {
        out.push(block([0.0, 1.25, 0.0], [4.4, 0.5, 4.2], 0.12, GOLD));
        out.push(block([0.0, 0.95, 2.2], [0.8, 0.8, 0.4], 0.25, GOLD));
    }

    let fierce = m.eyes == "fierce";
    for s in [-1.0f32, 1.0] {
        let x = s * 0.95;
        if m.eye_patches {
            out.push(oval(x * 1.02, 2.98, 0.82, 0.88, F + 0.01, accent));
        }
        out.push(oval(x, 3.0, 0.62, 0.68, F + 0.02, WHITE));
        out.push(oval(x, 2.95, 0.43, 0.5, F + 0.03, iris));
        if iris != BLACK {
            out.push(oval(x, 2.93, 0.23, 0.28, F + 0.04, BLACK));
        }
        out.push(oval(x - 0.16, 3.2, 0.15, 0.16, F + 0.05, WHITE));
        if fierce {
            out.push(line((s * 0.35, 3.55), (s * 1.75, 4.05), 0.28, F + 0.06, BLACK));
        }
        if m.cheeks {
            out.push(oval(s * 1.55, 2.15, 0.3, 0.19, F + 0.02, PINK));
        }
    }
    match m.mouth.as_str() {
        "beak" => out.push(prism(&[(-0.55, 2.45), (0.55, 2.45), (0.0, 1.65)], F, F + 0.55, GOLD)),
        kind => {
            out.push(oval(0.0, 1.95, 1.0, 0.62, F + 0.02, belly));
            out.push(oval(0.0, 2.27, 0.27, 0.17, F + 0.04, BLACK));
            for s in [-1.0f32, 1.0] {
                out.push(line((0.0, 2.15), (0.0, 1.85), 0.09, F + 0.04, BLACK));
                out.push(line((0.0, 1.87), (s * 0.25, 1.7), 0.09, F + 0.04, BLACK));
                out.push(line((s * 0.23, 1.7), (s * 0.5, 1.88), 0.09, F + 0.04, BLACK));
                if kind == "fangs" {
                    out.push(sticker(&[(s * 0.45, 1.78), (s * 0.18, 1.73), (s * 0.3, 1.35)], F + 0.05, WHITE));
                }
            }
        }
    }
}

pub fn build(m: &Model) -> Vec<Solid> {
    let mut out = Vec::new();
    if m.kind == "pet" {
        pet(m, &mut out);
    }
    for p in &m.parts {
        let center = [0, 1, 2].map(|a| p.pos[a] + p.size[a] / 2.0);
        out.push(block(center, p.size, 0.12, hex(&p.color, [160, 160, 170])));
    }
    out
}
