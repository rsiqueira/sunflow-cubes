//! Gerador "kite": uma grade de tentáculos de cubos pretos e brancos que saem de um bloco sólido.
//! Inspirado no BinaryKite.es do Structure Synth e na versão em Py4D descrita no blog smart-page.net
//! (cada cubo é transformado em relação ao anterior: avanço, leve redução linear e rotação por
//! ruído suave). Código original deste projeto.

use crate::es::{Obj, PrimKind};
use crate::math::{v3, M4};

#[derive(Clone, Debug)]
pub struct KiteParams {
    /// Tentáculos por lado da grade (grade quadrada).
    pub grid: u32,
    /// Cubos por tentáculo.
    pub length: u32,
    pub seed: u64,
    /// Rotação máxima por passo, em graus.
    pub twist: f64,
    /// Frequência do ruído ao longo do tentáculo e entre tentáculos vizinhos.
    pub freq_along: f64,
    pub freq_across: f64,
    /// Escala do último cubo em relação ao primeiro (redução linear).
    pub end_scale: f64,
    /// Passos iniciais em que a rotação cresce de 0 até o máximo (forma o bloco sólido).
    pub ramp: f64,
    /// Fração de cubos brancos.
    pub white: f64,
    /// Tamanho do cubo em relação ao espaçamento (1 = encostados).
    pub cube: f64,
}

impl Default for KiteParams {
    fn default() -> Self {
        KiteParams {
            grid: 20,
            length: 120,
            seed: 7,
            twist: 5.0,
            freq_along: 0.045,
            freq_across: 0.12,
            end_scale: 0.55,
            ramp: 14.0,
            white: 0.5,
            cube: 0.92,
        }
    }
}

fn hash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^= x >> 33;
    x
}

fn h3(seed: u64, x: i64, y: i64, z: i64) -> f64 {
    let k = hash(seed ^ hash((x as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ hash((y as u64).wrapping_mul(0xc2b2ae3d27d4eb4f) ^ (z as u64).wrapping_mul(0x165667b19e3779f9))));
    (k >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Ruído de valor 3D com interpolação suave, em [-1, 1].
fn noise3(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let (xi, yi, zi) = (x.floor() as i64, y.floor() as i64, z.floor() as i64);
    let (fx, fy, fz) = (x - xi as f64, y - yi as f64, z - zi as f64);
    let s = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v, w) = (s(fx), s(fy), s(fz));
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let c = |dx: i64, dy: i64, dz: i64| h3(seed, xi + dx, yi + dy, zi + dz);
    lerp(
        lerp(lerp(c(0, 0, 0), c(1, 0, 0), u), lerp(c(0, 1, 0), c(1, 1, 0), u), v),
        lerp(lerp(c(0, 0, 1), c(1, 0, 1), u), lerp(c(0, 1, 1), c(1, 1, 1), u), v),
        w,
    )
}

/// Ruído com duas oitavas.
fn fbm(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    (noise3(seed, x, y, z) + 0.5 * noise3(seed ^ 0x5bd1e995, x * 2.03, y * 2.03, z * 2.03)) / 1.5
}

fn around_center(m: M4) -> M4 {
    M4::translation(0.5, 0.5, 0.5).mul(&m).mul(&M4::translation(-0.5, -0.5, -0.5))
}

pub const WHITE: f64 = 0.86;
pub const BLACK: f64 = 0.07;

pub fn generate(p: &KiteParams) -> Vec<Obj> {
    let mut out = Vec::with_capacity((p.grid * p.grid * p.length) as usize);
    let shrink_per_step = if p.length > 1 {
        (p.end_scale.max(0.01)).powf(1.0 / (p.length - 1) as f64)
    } else {
        1.0
    };
    let cube = around_center(M4::scale(p.cube, p.cube, p.cube));
    for gy in 0..p.grid {
        for gz in 0..p.grid {
            let mut m = M4::translation(0.0, gy as f64, gz as f64);
            let (ay, az) = (gy as f64 * p.freq_across, gz as f64 * p.freq_across);
            for i in 0..p.length {
                let t = i as f64 * p.freq_along;
                let ramp = if p.ramp > 0.0 { (i as f64 / p.ramp).min(1.0) } else { 1.0 };
                let ramp = ramp * ramp * (3.0 - 2.0 * ramp);
                let ry = p.twist * ramp * fbm(p.seed, ay, az, t);
                let rz = p.twist * ramp * fbm(p.seed ^ 0xabcdef, ay + 31.7, az - 11.3, t);
                let rx = 0.5 * p.twist * ramp * fbm(p.seed ^ 0x1234567, ay - 7.1, az + 3.9, t);
                let r = (hash(p.seed ^ hash(((gy as u64) << 40) ^ ((gz as u64) << 20) ^ i as u64)) >> 11) as f64
                    / (1u64 << 53) as f64;
                let white = r < p.white;
                let g = if white { WHITE } else { BLACK };
                out.push(Obj {
                    kind: PrimKind::Box,
                    matrix: m.mul(&cube),
                    rgb: v3(g, g, g),
                    alpha: 1.0,
                    prev: None,
                    tri: None,
                });
                // próximo cubo: avança 1 em x, gira em torno do centro e encolhe um pouco
                let step = M4::translation(1.0, 0.0, 0.0)
                    .mul(&around_center(M4::rotation(v3(0.0, 1.0, 0.0), ry.to_radians())))
                    .mul(&around_center(M4::rotation(v3(0.0, 0.0, 1.0), rz.to_radians())))
                    .mul(&around_center(M4::rotation(v3(1.0, 0.0, 0.0), rx.to_radians())))
                    .mul(&around_center(M4::scale(shrink_per_step, shrink_per_step, shrink_per_step)));
                m = m.mul(&step);
            }
        }
    }
    out
}
