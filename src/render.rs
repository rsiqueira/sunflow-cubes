//! Renderizador de oclusão de ambiente: BVH, câmera pinhole do Sunflow, supersampling estratificado
//! e filtro Mitchell (raio de 2 pixels), em paralelo por blocos.

use crate::math::{v3, M4, V3};
use crate::scene::{linear_to_srgb, Camera, Material, Scene, Shape};
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy)]
struct Aabb {
    min: V3,
    max: V3,
}

impl Aabb {
    fn empty() -> Aabb {
        Aabb {
            min: v3(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: v3(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }
    fn grow(&mut self, p: V3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    fn join(&mut self, o: &Aabb) {
        self.min = self.min.min(o.min);
        self.max = self.max.max(o.max);
    }
    fn center(&self) -> V3 {
        (self.min + self.max) * 0.5
    }
    fn area(&self) -> f64 {
        let d = self.max - self.min;
        if d.x < 0.0 {
            return 0.0;
        }
        2.0 * (d.x * d.y + d.y * d.z + d.z * d.x)
    }
}

enum Geo {
    Box { inv: M4 },
    Tri { v0: V3, e1: V3, e2: V3 },
    Sphere { c: V3, r: f64 },
}

struct Item {
    geo: Geo,
    mat: u32,
}

struct Node {
    bounds: Aabb,
    /// Folha: primeiro item; interno: índice do filho direito (o esquerdo é o seguinte).
    idx: u32,
    count: u32,
    axis: u8,
}

pub struct Accel {
    items: Vec<Item>,
    nodes: Vec<Node>,
}

pub struct Hit {
    pub t: f64,
    pub n: V3,
    pub mat: u32,
}

const UNIT_CORNERS: [V3; 8] = [
    v3(0.0, 0.0, 0.0),
    v3(1.0, 0.0, 0.0),
    v3(0.0, 1.0, 0.0),
    v3(1.0, 1.0, 0.0),
    v3(0.0, 0.0, 1.0),
    v3(1.0, 0.0, 1.0),
    v3(0.0, 1.0, 1.0),
    v3(1.0, 1.0, 1.0),
];

impl Accel {
    pub fn build(scene: &Scene) -> (Accel, usize) {
        let mut items = Vec::new();
        let mut bounds = Vec::new();
        let mut skipped = 0;
        for p in &scene.prims {
            match &p.shape {
                Shape::Box { m } => {
                    let Some(inv) = m.inverse_affine() else {
                        skipped += 1;
                        continue;
                    };
                    let mut b = Aabb::empty();
                    for c in UNIT_CORNERS {
                        b.grow(m.point(c));
                    }
                    items.push(Item {
                        geo: Geo::Box { inv },
                        mat: p.mat as u32,
                    });
                    bounds.push(b);
                }
                Shape::Mesh { m, mesh } => {
                    for tri in &scene.meshes[*mesh] {
                        let a = m.point(tri[0]);
                        let b = m.point(tri[1]);
                        let c = m.point(tri[2]);
                        let mut bb = Aabb::empty();
                        bb.grow(a);
                        bb.grow(b);
                        bb.grow(c);
                        items.push(Item {
                            geo: Geo::Tri {
                                v0: a,
                                e1: b - a,
                                e2: c - a,
                            },
                            mat: p.mat as u32,
                        });
                        bounds.push(bb);
                    }
                }
                Shape::Sphere { c, r } => {
                    let rv = v3(*r, *r, *r);
                    items.push(Item {
                        geo: Geo::Sphere { c: *c, r: *r },
                        mat: p.mat as u32,
                    });
                    bounds.push(Aabb {
                        min: *c - rv,
                        max: *c + rv,
                    });
                }
            }
        }
        let mut idx: Vec<u32> = (0..items.len() as u32).collect();
        let centers: Vec<V3> = bounds.iter().map(|b| b.center()).collect();
        let mut nodes = Vec::with_capacity(items.len() * 2);
        if !items.is_empty() {
            build_node(&mut nodes, &mut idx, 0, items.len(), &bounds, &centers);
        }
        // reordena os itens na ordem das folhas
        let mut slots: Vec<Option<Item>> = items.into_iter().map(Some).collect();
        let items: Vec<Item> = idx.iter().map(|&i| slots[i as usize].take().unwrap()).collect();
        (Accel { items, nodes }, skipped)
    }

    fn intersect_item(&self, it: &Item, o: V3, d: V3, tmin: f64, tmax: f64) -> Option<(f64, V3)> {
        match &it.geo {
            Geo::Box { inv } => {
                let lo = inv.point(o);
                let ld = inv.vector(d);
                let mut t0 = tmin;
                let mut t1 = tmax;
                let mut axis = 0usize;
                let mut sign = 0.0;
                for a in 0..3 {
                    let (oa, da) = (lo[a], ld[a]);
                    if da.abs() < 1e-300 {
                        if oa < 0.0 || oa > 1.0 {
                            return None;
                        }
                        continue;
                    }
                    let inv_d = 1.0 / da;
                    let mut ta = (0.0 - oa) * inv_d;
                    let mut tb = (1.0 - oa) * inv_d;
                    let mut s = -1.0; // entra pela face 0 -> normal -eixo
                    if ta > tb {
                        std::mem::swap(&mut ta, &mut tb);
                        s = 1.0;
                    }
                    if ta > t0 {
                        t0 = ta;
                        axis = a;
                        sign = s;
                    }
                    if tb < t1 {
                        t1 = tb;
                    }
                    if t0 > t1 {
                        return None;
                    }
                }
                if sign == 0.0 {
                    // origem dentro da caixa: ignora (raios saem da superfície para fora)
                    return None;
                }
                let mut ln = v3(0.0, 0.0, 0.0);
                match axis {
                    0 => ln.x = sign,
                    1 => ln.y = sign,
                    _ => ln.z = sign,
                }
                Some((t0, M4::normal_from_inverse(inv, ln)))
            }
            Geo::Tri { v0, e1, e2 } => {
                let p = d.cross(*e2);
                let det = e1.dot(p);
                if det.abs() < 1e-300 {
                    return None;
                }
                let id = 1.0 / det;
                let s = o - *v0;
                let u = s.dot(p) * id;
                if !(0.0..=1.0).contains(&u) {
                    return None;
                }
                let q = s.cross(*e1);
                let v = d.dot(q) * id;
                if v < 0.0 || u + v > 1.0 {
                    return None;
                }
                let t = e2.dot(q) * id;
                if t <= tmin || t >= tmax {
                    return None;
                }
                Some((t, e1.cross(*e2)))
            }
            Geo::Sphere { c, r } => {
                let oc = o - *c;
                let a = d.dot(d);
                let b = oc.dot(d);
                let cc = oc.dot(oc) - r * r;
                let disc = b * b - a * cc;
                if disc < 0.0 {
                    return None;
                }
                let sq = disc.sqrt();
                let mut t = (-b - sq) / a;
                if t <= tmin {
                    t = (-b + sq) / a;
                }
                if t <= tmin || t >= tmax {
                    return None;
                }
                Some((t, (o + d * t) - *c))
            }
        }
    }

    fn traverse(&self, o: V3, d: V3, tmin: f64, mut tmax: f64, any: bool) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv = v3(1.0 / d.x, 1.0 / d.y, 1.0 / d.z);
        let neg = [inv.x < 0.0, inv.y < 0.0, inv.z < 0.0];
        let mut stack = [0u32; 128];
        let mut sp = 0usize;
        let mut node = 0u32;
        let mut best: Option<Hit> = None;
        loop {
            let n = &self.nodes[node as usize];
            if slab(&n.bounds, o, inv, tmin, tmax) {
                if n.count > 0 {
                    for k in n.idx..n.idx + n.count {
                        let it = &self.items[k as usize];
                        if let Some((t, nrm)) = self.intersect_item(it, o, d, tmin, tmax) {
                            if any {
                                return Some(Hit {
                                    t,
                                    n: nrm,
                                    mat: it.mat,
                                });
                            }
                            tmax = t;
                            best = Some(Hit {
                                t,
                                n: nrm,
                                mat: it.mat,
                            });
                        }
                    }
                } else {
                    // visita primeiro o filho mais próximo
                    let (first, second) = if neg[n.axis as usize] {
                        (n.idx, node + 1)
                    } else {
                        (node + 1, n.idx)
                    };
                    stack[sp] = second;
                    sp += 1;
                    node = first;
                    continue;
                }
            }
            if sp == 0 {
                break;
            }
            sp -= 1;
            node = stack[sp];
        }
        best
    }

    pub fn closest(&self, o: V3, d: V3) -> Option<Hit> {
        self.traverse(o, d, 0.0, f64::INFINITY, false)
    }

    pub fn occluded(&self, o: V3, d: V3, tmax: f64) -> bool {
        self.traverse(o, d, 0.0, tmax, true).is_some()
    }
}

#[inline]
fn slab(b: &Aabb, o: V3, inv: V3, tmin: f64, tmax: f64) -> bool {
    let tx1 = (b.min.x - o.x) * inv.x;
    let tx2 = (b.max.x - o.x) * inv.x;
    let mut t0 = tx1.min(tx2).max(tmin);
    let mut t1 = tx1.max(tx2).min(tmax);
    let ty1 = (b.min.y - o.y) * inv.y;
    let ty2 = (b.max.y - o.y) * inv.y;
    t0 = t0.max(ty1.min(ty2));
    t1 = t1.min(ty1.max(ty2));
    let tz1 = (b.min.z - o.z) * inv.z;
    let tz2 = (b.max.z - o.z) * inv.z;
    t0 = t0.max(tz1.min(tz2));
    t1 = t1.min(tz1.max(tz2));
    t0 <= t1
}

fn build_node(nodes: &mut Vec<Node>, idx: &mut [u32], start: usize, end: usize, bounds: &[Aabb], centers: &[V3]) -> u32 {
    let me = nodes.len() as u32;
    let mut bb = Aabb::empty();
    let mut cb = Aabb::empty();
    for &i in &idx[start..end] {
        bb.join(&bounds[i as usize]);
        cb.grow(centers[i as usize]);
    }
    nodes.push(Node {
        bounds: bb,
        idx: start as u32,
        count: (end - start) as u32,
        axis: 0,
    });
    let n = end - start;
    if n <= 2 {
        return me;
    }
    // SAH com 16 baldes no maior eixo dos centros
    let ext = cb.max - cb.min;
    let axis = if ext.x >= ext.y && ext.x >= ext.z {
        0
    } else if ext.y >= ext.z {
        1
    } else {
        2
    };
    let lo = cb.min[axis];
    let span = ext[axis];
    let mid;
    if span <= 0.0 {
        if n <= 4 {
            return me;
        }
        mid = start + n / 2;
    } else {
        const B: usize = 16;
        let mut bins = [(Aabb::empty(), 0usize); B];
        let bin_of = |c: f64| (((c - lo) / span * B as f64) as usize).min(B - 1);
        for &i in &idx[start..end] {
            let b = bin_of(centers[i as usize][axis]);
            bins[b].0.join(&bounds[i as usize]);
            bins[b].1 += 1;
        }
        let mut best = (f64::INFINITY, 0usize);
        for split in 1..B {
            let mut lb = Aabb::empty();
            let mut lc = 0;
            for b in &bins[..split] {
                lb.join(&b.0);
                lc += b.1;
            }
            let mut rb = Aabb::empty();
            let mut rc = 0;
            for b in &bins[split..] {
                rb.join(&b.0);
                rc += b.1;
            }
            if lc == 0 || rc == 0 {
                continue;
            }
            let cost = lb.area() * lc as f64 + rb.area() * rc as f64;
            if cost < best.0 {
                best = (cost, split);
            }
        }
        let leaf_cost = bb.area() * n as f64;
        if n <= 4 && best.0 >= leaf_cost {
            return me;
        }
        if best.0.is_infinite() {
            mid = start + n / 2;
            idx[start..end].sort_by(|a, b| centers[*a as usize][axis].total_cmp(&centers[*b as usize][axis]));
        } else {
            let split = best.1;
            let slice = &mut idx[start..end];
            let mut l = 0;
            for k in 0..slice.len() {
                if bin_of(centers[slice[k] as usize][axis]) < split {
                    slice.swap(l, k);
                    l += 1;
                }
            }
            mid = start + l;
        }
    }
    build_node(nodes, idx, start, mid, bounds, centers);
    let right = build_node(nodes, idx, mid, end, bounds, centers);
    let node = &mut nodes[me as usize];
    node.count = 0;
    node.idx = right;
    node.axis = axis as u8;
    me
}

// ---------------------------------------------------------------- amostragem

#[inline]
fn hash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^= x >> 33;
    x
}

struct Rng(u64);
impl Rng {
    #[inline]
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        (hash(self.0) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

fn basis(n: V3) -> (V3, V3) {
    let a = if n.x.abs() > 0.9 { v3(0.0, 1.0, 0.0) } else { v3(1.0, 0.0, 0.0) };
    let u = a.cross(n).norm();
    let v = n.cross(u);
    (u, v)
}

pub struct RenderOpts {
    /// Amostras de câmera por pixel (lado da grade: 4 => 16 amostras).
    pub aa_side: u32,
    /// Multiplicador do número de raios de oclusão de cada shader.
    pub ao_mul: f64,
    pub srgb_output: bool,
    pub width: u32,
    pub height: u32,
    /// Deslocamento do centro do pixel na câmera (ajuste fino de meio pixel).
    pub pixel_offset: (f64, f64),
}

struct Ctx<'a> {
    scene: &'a Scene,
    accel: &'a Accel,
    cam: CamBasis,
    opts: &'a RenderOpts,
}

struct CamBasis {
    eye: V3,
    u: V3,
    v: V3,
    w: V3,
    au: f64,
    av: f64,
}

impl CamBasis {
    fn new(c: &Camera) -> CamBasis {
        let w = (c.eye - c.target).norm();
        let u = c.up.cross(w).norm();
        let v = w.cross(u);
        let au = (c.fov.to_radians() * 0.5).tan();
        CamBasis {
            eye: c.eye,
            u,
            v,
            w,
            au,
            av: au / c.aspect,
        }
    }
}

impl<'a> Ctx<'a> {
    fn ao(&self, p: V3, n: V3, samples: u32, dist: f64, rng: &mut Rng) -> f64 {
        let (bu, bv) = basis(n);
        let eps = 1e-9 * (1.0 + p.max_abs());
        let origin = p + n * eps;
        // estratificado em grade sqrt(n) x sqrt(n) quando possível
        let side = (samples as f64).sqrt().floor().max(1.0) as u32;
        let strat = side * side;
        let mut free = 0.0f64;
        for i in 0..samples {
            let (mut xi, mut xj) = (rng.next(), rng.next());
            if i < strat {
                xi = ((i % side) as f64 + xi) / side as f64;
                xj = ((i / side) as f64 + xj) / side as f64;
            }
            let phi = 2.0 * std::f64::consts::PI * xi;
            let sin_t = xj.sqrt();
            let cos_t = (1.0 - xj).sqrt();
            let d = bu * (phi.cos() * sin_t) + bv * (phi.sin() * sin_t) + n * cos_t;
            if !self.accel.occluded(origin, d, dist) {
                free += match self.scene.sky {
                    None => 1.0,
                    Some((up, k)) => 1.0 - k * (1.0 - (d.dot(up) + 1.0) * 0.5),
                };
            }
        }
        free / samples as f64
    }

    fn shade(&self, o: V3, d: V3, rng: &mut Rng) -> V3 {
        let Some(hit) = self.accel.closest(o, d) else {
            return self.scene.background;
        };
        let p = o + d * hit.t;
        let mut n = hit.n.norm();
        if n.dot(d) > 0.0 {
            n = -n;
        }
        let scale = |s: u32| ((s as f64 * self.opts.ao_mul).round() as u32).max(1);
        match self.scene.materials[hit.mat as usize] {
            Material::AmbOcc {
                bright,
                dark,
                samples,
                dist,
            } => {
                let f = self.ao(p, n, scale(samples), dist, rng);
                bright * f + dark * (1.0 - f)
            }
            Material::Diffuse { color } => {
                let g = &self.scene.gi;
                let f = self.ao(p, n, scale(g.samples), g.maxdist, rng);
                (g.bright * f + g.dark * (1.0 - f)).mul_elem(color)
            }
            Material::Black => v3(0.0, 0.0, 0.0),
        }
    }

    /// Cor de uma amostra na posição contínua (sx, sy), y para baixo.
    fn sample(&self, sx: f64, sy: f64, rng: &mut Rng) -> V3 {
        let (w, h) = (self.opts.width as f64, self.opts.height as f64);
        let x = sx - self.opts.pixel_offset.0;
        let y = (h - 1.0) - (sy - self.opts.pixel_offset.1);
        let du = -self.cam.au + 2.0 * self.cam.au * x / (w - 1.0);
        let dv = -self.cam.av + 2.0 * self.cam.av * y / (h - 1.0);
        let d = (self.cam.u * du + self.cam.v * dv - self.cam.w).norm();
        self.shade(self.cam.eye, d, rng)
    }
}

fn mitchell(x: f64) -> f64 {
    const B: f64 = 1.0 / 3.0;
    const C: f64 = 1.0 / 3.0;
    let x = x.abs();
    let x2 = x * x;
    if x > 2.0 {
        0.0
    } else if x > 1.0 {
        ((-B - 6.0 * C) * x * x2 + (6.0 * B + 30.0 * C) * x2 + (-12.0 * B - 48.0 * C) * x + (8.0 * B + 24.0 * C)) / 6.0
    } else {
        ((12.0 - 9.0 * B - 6.0 * C) * x * x2 + (-18.0 + 12.0 * B + 6.0 * C) * x2 + (6.0 - 2.0 * B)) / 6.0
    }
}

pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

pub fn render(scene: &Scene, cam: &Camera, accel: &Accel, opts: &RenderOpts, progress: bool) -> Image {
    let ctx = Ctx {
        scene,
        accel,
        cam: CamBasis::new(cam),
        opts,
    };
    let (w, h) = (opts.width as i64, opts.height as i64);
    const TILE: i64 = 32;
    const R: i64 = 2;
    let tiles: Vec<(i64, i64)> = (0..(h + TILE - 1) / TILE)
        .flat_map(|ty| (0..(w + TILE - 1) / TILE).map(move |tx| (tx * TILE, ty * TILE)))
        .collect();
    let side = opts.aa_side.max(1) as i64;
    let done = AtomicUsize::new(0);
    let total = tiles.len();
    let results: Vec<((i64, i64), Vec<V3>)> = tiles
        .par_iter()
        .map(|&(x0, y0)| {
            let x1 = (x0 + TILE).min(w);
            let y1 = (y0 + TILE).min(h);
            // amostras dos pixels do bloco + borda do filtro
            let bx0 = (x0 - R).max(0);
            let by0 = (y0 - R).max(0);
            let bx1 = (x1 + R).min(w);
            let by1 = (y1 + R).min(h);
            let bw = (bx1 - bx0) as usize;
            let per = (side * side) as usize;
            let mut samples: Vec<(f64, f64, V3)> = Vec::with_capacity(bw * (by1 - by0) as usize * per);
            for py in by0..by1 {
                for px in bx0..bx1 {
                    let mut rng = Rng(hash((py as u64) << 32 | px as u64));
                    for s in 0..per as i64 {
                        let sx = px as f64 + ((s % side) as f64 + rng.next()) / side as f64;
                        let sy = py as f64 + ((s / side) as f64 + rng.next()) / side as f64;
                        let c = ctx.sample(sx, sy, &mut rng);
                        samples.push((sx, sy, c));
                    }
                }
            }
            let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0)) as usize);
            for py in y0..y1 {
                for px in x0..x1 {
                    let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
                    let mut acc = v3(0.0, 0.0, 0.0);
                    let mut wsum = 0.0;
                    for ny in (py - R).max(by0)..(py + R + 1).min(by1) {
                        for nx in (px - R).max(bx0)..(px + R + 1).min(bx1) {
                            let base = (((ny - by0) as usize) * bw + (nx - bx0) as usize) * per;
                            for &(sx, sy, c) in &samples[base..base + per] {
                                let wgt = mitchell(sx - cx) * mitchell(sy - cy);
                                if wgt != 0.0 {
                                    acc = acc + c * wgt;
                                    wsum += wgt;
                                }
                            }
                        }
                    }
                    out.push(if wsum != 0.0 { acc / wsum } else { v3(0.0, 0.0, 0.0) });
                }
            }
            if progress {
                let k = done.fetch_add(1, Ordering::Relaxed) + 1;
                if k % (total / 20).max(1) == 0 || k == total {
                    eprint!("\r  render {:3}%", k * 100 / total);
                }
            }
            ((x0, y0), out)
        })
        .collect();
    if progress {
        eprintln!();
    }
    let mut rgb = vec![0u8; (w * h * 3) as usize];
    let enc = |c: f64| {
        let c = c.clamp(0.0, 1.0);
        let c = if opts.srgb_output { linear_to_srgb(c) } else { c };
        (c * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
    };
    for ((x0, y0), out) in results {
        let x1 = (x0 + TILE).min(w);
        let mut k = 0;
        for py in y0..(y0 + TILE).min(h) {
            for px in x0..x1 {
                let c = out[k];
                k += 1;
                let o = ((py * w + px) * 3) as usize;
                rgb[o] = enc(c.x);
                rgb[o + 1] = enc(c.y);
                rgb[o + 2] = enc(c.z);
            }
        }
    }
    Image {
        width: opts.width,
        height: opts.height,
        rgb,
    }
}

pub fn write_png(img: &Image, path: &std::path::Path) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), img.width, img.height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&img.rgb).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn read_png(path: &std::path::Path) -> Result<Image, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(f));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut rd = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; rd.output_buffer_size()];
    let info = rd.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let ch = info.color_type.samples();
    let mut rgb = Vec::with_capacity((info.width * info.height * 3) as usize);
    for px in buf[..info.buffer_size()].chunks(ch) {
        match ch {
            1 | 2 => rgb.extend_from_slice(&[px[0], px[0], px[0]]),
            _ => rgb.extend_from_slice(&px[..3]),
        }
    }
    Ok(Image {
        width: info.width,
        height: info.height,
        rgb,
    })
}
