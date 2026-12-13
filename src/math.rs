//! Vetores e matrizes 4x4 (afins) em f64.

use std::ops::{Add, Div, Index, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 0.0 {
            self / l
        } else {
            self
        }
    }
    pub fn min(self, o: V3) -> V3 {
        v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    pub fn max(self, o: V3) -> V3 {
        v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
    pub fn mul_elem(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn max_abs(self) -> f64 {
        self.x.abs().max(self.y.abs()).max(self.z.abs())
    }
}

impl Index<usize> for V3 {
    type Output = f64;
    fn index(&self, i: usize) -> &f64 {
        match i {
            0 => &self.x,
            1 => &self.y,
            _ => &self.z,
        }
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, s: f64) -> V3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f64> for V3 {
    type Output = V3;
    fn div(self, s: f64) -> V3 {
        v3(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// Matriz 4x4, m[linha][coluna]. Pontos são vetores-coluna: p' = M * p.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M4 {
    pub m: [[f64; 4]; 4],
}

impl M4 {
    pub const IDENTITY: M4 = M4 {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub fn translation(x: f64, y: f64, z: f64) -> M4 {
        let mut r = M4::IDENTITY;
        r.m[0][3] = x;
        r.m[1][3] = y;
        r.m[2][3] = z;
        r
    }

    pub fn scale(x: f64, y: f64, z: f64) -> M4 {
        let mut r = M4::IDENTITY;
        r.m[0][0] = x;
        r.m[1][1] = y;
        r.m[2][2] = z;
        r
    }

    /// Rotação em torno de um eixo (ângulo em radianos), igual à Matrix4::Rotation do Structure Synth.
    pub fn rotation(axis: V3, angle: f64) -> M4 {
        let a = axis.norm();
        let (s, c) = angle.sin_cos();
        let omc = 1.0 - c;
        let (x, y, z) = (a.x, a.y, a.z);
        let mut r = M4::IDENTITY;
        r.m[0][0] = x * x * omc + c;
        r.m[1][0] = x * y * omc + z * s;
        r.m[2][0] = x * z * omc - y * s;
        r.m[0][1] = x * y * omc - z * s;
        r.m[1][1] = y * y * omc + c;
        r.m[2][1] = y * z * omc + x * s;
        r.m[0][2] = x * z * omc + y * s;
        r.m[1][2] = y * z * omc - x * s;
        r.m[2][2] = z * z * omc + c;
        r
    }

    /// 16 valores em ordem de coluna (formato "transform col" do Sunflow).
    pub fn from_col_major(v: &[f64]) -> M4 {
        let mut r = M4::IDENTITY;
        for col in 0..4 {
            for row in 0..4 {
                r.m[row][col] = v[col * 4 + row];
            }
        }
        r
    }

    /// 16 valores em ordem de linha (formato "transform row" do Sunflow).
    pub fn from_row_major(v: &[f64]) -> M4 {
        let mut r = M4::IDENTITY;
        for row in 0..4 {
            for col in 0..4 {
                r.m[row][col] = v[row * 4 + col];
            }
        }
        r
    }

    pub fn mul(&self, o: &M4) -> M4 {
        let mut r = M4 { m: [[0.0; 4]; 4] };
        for i in 0..4 {
            for j in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += self.m[i][k] * o.m[k][j];
                }
                r.m[i][j] = s;
            }
        }
        r
    }

    pub fn point(&self, p: V3) -> V3 {
        let m = &self.m;
        v3(
            m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3],
            m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3],
            m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3],
        )
    }

    pub fn vector(&self, p: V3) -> V3 {
        let m = &self.m;
        v3(
            m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z,
            m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z,
            m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z,
        )
    }

    /// Transforma uma normal: (M^-1)^T * n, a partir da inversa já calculada.
    pub fn normal_from_inverse(inv: &M4, n: V3) -> V3 {
        let m = &inv.m;
        v3(
            m[0][0] * n.x + m[1][0] * n.y + m[2][0] * n.z,
            m[0][1] * n.x + m[1][1] * n.y + m[2][1] * n.z,
            m[0][2] * n.x + m[1][2] * n.y + m[2][2] * n.z,
        )
    }

    pub fn col(&self, c: usize) -> V3 {
        v3(self.m[0][c], self.m[1][c], self.m[2][c])
    }

    /// Inversa de uma matriz afim (última linha 0 0 0 1). None se for singular.
    pub fn inverse_affine(&self) -> Option<M4> {
        let m = &self.m;
        let a = [
            [m[0][0], m[0][1], m[0][2]],
            [m[1][0], m[1][1], m[1][2]],
            [m[2][0], m[2][1], m[2][2]],
        ];
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        if det == 0.0 || !det.is_finite() {
            return None;
        }
        let id = 1.0 / det;
        let mut inv = [[0.0; 3]; 3];
        inv[0][0] = (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * id;
        inv[0][1] = (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * id;
        inv[0][2] = (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * id;
        inv[1][0] = (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * id;
        inv[1][1] = (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * id;
        inv[1][2] = (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * id;
        inv[2][0] = (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * id;
        inv[2][1] = (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * id;
        inv[2][2] = (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * id;
        let t = v3(m[0][3], m[1][3], m[2][3]);
        let mut r = M4::IDENTITY;
        for i in 0..3 {
            for j in 0..3 {
                r.m[i][j] = inv[i][j];
            }
            r.m[i][3] = -(inv[i][0] * t.x + inv[i][1] * t.y + inv[i][2] * t.z);
        }
        Some(r)
    }
}

#[inline]
pub(crate) fn hash(mut x: u64) -> u64 {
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
pub(crate) fn noise3(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let (xi, yi, zi) = (x.floor() as i64, y.floor() as i64, z.floor() as i64);
    let (fx, fy, fz) = (x - xi as f64, y - yi as f64, z - zi as f64);
    let s = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v, w) = (s(fx), s(fy), s(fz));
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let c = |dx: i64, dy: i64, dz: i64| h3(seed, xi.wrapping_add(dx), yi.wrapping_add(dy), zi.wrapping_add(dz));
    lerp(
        lerp(lerp(c(0, 0, 0), c(1, 0, 0), u), lerp(c(0, 1, 0), c(1, 1, 0), u), v),
        lerp(lerp(c(0, 0, 1), c(1, 0, 1), u), lerp(c(0, 1, 1), c(1, 1, 1), u), v),
        w,
    )
}
