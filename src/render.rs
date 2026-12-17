//! Renderizador de oclusão de ambiente: BVH, câmera pinhole do Sunflow, supersampling estratificado
//! e filtro Mitchell (raio de 2 pixels), em paralelo por blocos.

use crate::math::{hash, v3, M4, V3};
use crate::scene::{linear_to_srgb, Camera, Light, Material, Scene, Shape};
#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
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
    /// Vidro: raios que nascem dentro dele saem pela face oposta, e a oclusão o atravessa.
    clear: bool,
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
                        clear: scene.materials[p.mat].is_transparent(),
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
                            clear: scene.materials[p.mat].is_transparent(),
                        });
                        bounds.push(bb);
                    }
                }
                Shape::Sphere { c, r } => {
                    let rv = v3(*r, *r, *r);
                    items.push(Item {
                        geo: Geo::Sphere { c: *c, r: *r },
                        mat: p.mat as u32,
                        clear: scene.materials[p.mat].is_transparent(),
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
                let mut out_axis = 0usize;
                let mut out_sign = 0.0;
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
                        out_axis = a;
                        out_sign = -s;
                    }
                    if t0 > t1 {
                        return None;
                    }
                }
                if sign == 0.0 {
                    // origem dentro da caixa: os opacos ignoram (como no Sunflow, raios saem da superfície
                    // para fora e cubos sobrepostos não se tampam); no vidro o raio sai pela face oposta
                    if !it.clear || out_sign == 0.0 || t1 >= tmax {
                        return None;
                    }
                    let mut ln = v3(0.0, 0.0, 0.0);
                    match out_axis {
                        0 => ln.x = out_sign,
                        1 => ln.y = out_sign,
                        _ => ln.z = out_sign,
                    }
                    return Some((t1, M4::normal_from_inverse(inv, ln)));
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
        // (any: consulta de sombra/oclusão; o vidro não tampa)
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
                        if any && it.clear {
                            continue;
                        }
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

    pub fn has_clear(&self) -> bool {
        self.items.iter().any(|i| i.clear)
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

#[derive(Clone, Copy)]
pub enum Texture {
    Plain,
    Noise(f64, f64),
    Charcoal([u8; 3]),
    Concrete,
}

pub struct RenderOpts {
    pub texture: Texture,
    pub bg_bottom: Option<V3>,
    pub floor: Option<f64>,
    /// Amostras de câmera por pixel (lado da grade: 4 => 16 amostras).
    pub aa_side: u32,
    /// Multiplicador do número de raios de oclusão de cada shader.
    pub ao_mul: f64,
    pub srgb_output: bool,
    pub width: u32,
    pub height: u32,
    /// Deslocamento do centro do pixel na câmera (ajuste fino de meio pixel).
    pub pixel_offset: (f64, f64),
    /// Com sol: o fundo vem de --bg (senão, o céu aparece atrás).
    pub light_bg: bool,
    pub studio: bool,
    pub fog: Option<(f64, V3)>,
}

pub(crate) struct Ctx<'a> {
    scene: &'a Scene,
    accel: &'a Accel,
    cam: CamBasis,
    studio_key: Option<V3>,
    opts: &'a RenderOpts,
    /// (raio, distância de foco) da lente fina
    lens: Option<(f64, f64)>,
    has_clear: bool,
    /// Fundo pedido com --bg na iluminação com sol (já convertido para antes do mapeamento de tons).
    camera_bg: Option<V3>,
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

// Textura em coordenadas da cena. Mudar a câmera não desloca as manchas.
fn surface_factor(p: V3, texture: Option<(f64, f64)>) -> f64 {
    let Some((amount, frequency)) = texture else { return 1.0 };
    let q = p * frequency;
    let noise = |seed, f: f64| crate::math::noise3(seed, q.x*f, q.y*f, q.z*f);
    let fine = noise(37, 1.0);
    let mottling = noise(71, 0.23);
    (1.0 + amount * (fine + 0.32*mottling - 0.22)).clamp(0.12, 1.6)
}

// Pequenas variações de cor e de inclinação sobre uma base de pedra fosca.
fn grit(p: V3, n: V3, frequency: f64) -> (f64, V3) {
    let (u, v) = basis(n);
    let q = p * frequency;
    let noise = |seed, f| crate::math::noise3(seed, q.x*f, q.y*f, q.z*f);
    let tone = 1.0 + 0.21*noise(117, 1.) + 0.09*noise(179, 0.19) + 0.05*noise(33, 0.047);
    let slope = u * noise(231, 1.6) + v * noise(47, 1.6);
    (tone, (n + slope * 0.24).norm())
}

impl Texture {
    const LIGHT_GRAIN: f64 = 0.069;

    fn albedo(self, mat: &Material, factor: f64) -> V3 {
        let peak = match (self, mat) {
            (Self::Concrete, Material::AmbOcc { .. } | Material::Diffuse { .. } | Material::Shiny { .. }) =>
                1.0 + Self::LIGHT_GRAIN * (1.0 + 0.45 + 0.18),
            _ => 0.0,
        };
        mat.albedo(factor, peak)
    }

    fn factor(self, p: V3, mat: &Material) -> f64 {
        match self {
            Self::Plain => 1.0,
            Self::Noise(amount, freq) => surface_factor(p, Some((amount, freq))),
            Self::Charcoal(color) if mat.hex() == Some(color) => surface_factor(p, Some((0.54, 9.0))),
            Self::Charcoal(_) => 1.0,
            Self::Concrete => {
                // Rotação ortogonal para que a malha de ruído não acompanhe as arestas.
                let q = v3(p.x + 2.*p.y + 2.*p.z, 2.*p.x + p.y - 2.*p.z, -2.*p.x + 2.*p.y - p.z) / 3.;
                let noise = |seed, f| crate::math::noise3(seed, q.x*f, q.y*f, q.z*f);
                let grain = noise(37, 145.) + 0.45*noise(71, 63.) + 0.18*noise(103, 17.);
                let dark = mat.hex().is_some_and(|rgb| rgb.into_iter().all(|c| c <= 64));
                if dark { (0.91 + 0.51*grain).clamp(0.15, 1.65) } else { 1. + Self::LIGHT_GRAIN*grain }
            }
        }
    }
}

impl<'a> Ctx<'a> {
    // O degradê é um fundo fotográfico. A iluminação e os reflexos usam o céu original.
    fn backdrop(&self, d: V3, top: V3) -> V3 {
        let Some(bottom) = self.opts.bg_bottom else { return top };
        let y = d.dot(self.cam.v) / (-d.dot(self.cam.w) * self.cam.av);
        let t = (0.5 - 0.5*y).clamp(0.0, 1.0);
        let c = self.scene.background * (1.0-t) + bottom * t;
        match &self.scene.light {
            Some(l) => v3(untone(c.x,l), untone(c.y,l), untone(c.z,l)),
            None => c,
        }
    }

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

    /// Vidro e espelho: os raios seguintes (origem, direção, filtro de cor). Perto da câmera o vidro segue
    /// os dois caminhos (reflexo e refração) com o peso de Fresnel; mais fundo, sorteia um.
    fn specular(&self, mat: &Material, p: V3, d: V3, n_out: V3, depth: u32, rng: &mut Rng) -> Option<[(V3, V3, V3); 2]> {
        let eps = 1e-7 * (1.0 + p.max_abs());
        let zero = (p, d, v3(0.0, 0.0, 0.0));
        match *mat {
            Material::Mirror { color } => {
                let n = if n_out.dot(d) > 0.0 { -n_out } else { n_out };
                let r = d - n * (2.0 * d.dot(n));
                Some([(p + n * eps, r.norm(), color), zero])
            }
            Material::Glass { color, eta } => {
                let entering = n_out.dot(d) < 0.0;
                let n = if entering { n_out } else { -n_out };
                let er = if entering { 1.0 / eta } else { eta };
                let cos_i = (-d.dot(n)).clamp(0.0, 1.0);
                let k = 1.0 - er * er * (1.0 - cos_i * cos_i);
                let r0 = ((1.0 - eta) / (1.0 + eta)).powi(2);
                let fres = if k < 0.0 { 1.0 } else { r0 + (1.0 - r0) * (1.0 - cos_i).powi(5) };
                let refl = (p + n * eps, (d + n * (2.0 * cos_i)).norm(), v3(1.0, 1.0, 1.0));
                // a cor tinge ao entrar (uma vez por travessia)
                let tint = if entering { color } else { v3(1.0, 1.0, 1.0) };
                let refr = (p - n * eps, (d * er + n * (er * cos_i - k.max(0.0).sqrt())).norm(), tint);
                if k < 0.0 {
                    Some([refl, zero])
                } else if depth < 3 {
                    Some([(refl.0, refl.1, refl.2 * fres), (refr.0, refr.1, refr.2 * (1.0 - fres))])
                } else if rng.next() < fres {
                    Some([refl, zero])
                } else {
                    Some([refr, zero])
                }
            }
            _ => None,
        }
    }

    // O Sunflow soma a reflexão à base difusa. A incidência rasante tende
    // ao branco e a normal reflete a cor do material multiplicada por refl.
    fn shiny(&self, mat: &Material, p: V3, d: V3, n: V3, depth: u32, rng: &mut Rng) -> V3 {
        let zero = v3(0., 0., 0.);
        let Material::Shiny { color, refl } = *mat else { return zero };
        if depth >= MAX_SPECULAR {
            return zero;
        }
        let cos = (-d.dot(n)).clamp(0., 1.);
        let base = color * refl;
        let weight = base + (v3(1., 1., 1.) - base) * (1. - cos).powi(5);
        let origin = p + n * (1e-7 * (1. + p.max_abs()));
        let dir = (d + n * (2. * cos)).norm();
        let reflected = match &self.scene.light {
            Some(l) => self.radiance(l, origin, dir, rng, 0, depth + 1),
            None => self.shade(origin, dir, rng, depth + 1),
        };
        reflected.mul_elem(weight)
    }

    // Piso de estúdio. Amostra uma direção perto da reflexão perfeita por
    // raio de câmera. O desfoque cresce com a distância ao ponto refletido.
    fn floor(&self, p: V3, d: V3, rng: &mut Rng) -> V3 {
        let normal = v3(0., 0., 1.);
        let reflected = v3(d.x, d.y, -d.z);
        let (u, v) = basis(reflected);
        let phi = std::f64::consts::TAU * rng.next();
        let radius = 0.022 * rng.next().sqrt();
        let dir = (reflected + (u * phi.cos() + v * phi.sin()) * radius).norm();
        let color = self.shade(p, v3(dir.x, dir.y, dir.z.abs()), rng, 1);
        let samples = (8.0 * self.opts.ao_mul).round().max(1.) as u32;
        let visibility = self.ao(p, normal, samples, f64::INFINITY, rng);
        self.scene.background * (0.66 * visibility) + color * 0.34
    }

    fn shade(&self, o: V3, d: V3, rng: &mut Rng, depth: u32) -> V3 {
        self.shade_hit(o, d, rng, depth, self.accel.closest(o, d))
    }

    fn shade_hit(&self, o: V3, d: V3, rng: &mut Rng, depth: u32, hit: Option<Hit>) -> V3 {
        if depth == 0 && d.z < -1e-8 {
            if let Some(z) = self.opts.floor {
                let t = (z - o.z) / d.z;
                if t > 0.0 && t < hit.as_ref().map_or(f64::INFINITY, |h| h.t) {
                    return self.floor(o + d * t, d, rng);
                }
            }
        }
        let Some(hit) = hit else {
            let bg = self.scene.background;
            return if depth == 0 { self.backdrop(d, bg) } else { bg };
        };
        let p = o + d * hit.t;
        let mat = &self.scene.materials[hit.mat as usize];
        if let Some(rays) = self.specular(mat, p, d, hit.n.norm(), depth, rng) {
            let mut c = v3(0.0, 0.0, 0.0);
            if depth < MAX_SPECULAR {
                for (o2, d2, f) in rays {
                    if f.x + f.y + f.z > 0.0 {
                        c = c + self.shade(o2, d2, rng, depth + 1).mul_elem(f);
                    }
                }
            }
            return c;
        }
        let mut n = hit.n.norm();
        if n.dot(d) > 0.0 {
            n = -n;
        }
        let scale = |s: u32| ((s as f64 * self.opts.ao_mul).round() as u32).max(1);
        if let Some(key) = self.studio_key {
            let (color, texture) = match *mat {
                Material::Grit { color, frequency } => (color, grit(p, n, frequency).0),
                Material::Diffuse { color } | Material::Shiny { color, .. } =>
                    (color, self.opts.texture.factor(p, mat)),
                _ => return v3(0., 0., 0.),
            };
            // Lambert diffuse in linear space. Only local contact shading attenuates
            // the studio lights, so enclosed faces retain their material contrast.
            let visibility = self.ao(p, n, scale(16), 1.45, rng);
            let light = (1.12 + 2.35 * n.dot(key).max(0.)) / std::f64::consts::PI;
            return color * (texture * light * (0.72 + 0.28 * visibility))
                + self.shiny(mat, p, d, n, depth, rng);
        }
        match *mat {
            Material::AmbOcc {
                bright,
                dark,
                samples,
                dist,
            } => {
                let f = self.ao(p, n, scale(samples), dist, rng);
                (bright * f + dark * (1.0 - f)) * self.opts.texture.factor(p, mat)
            }
            Material::Grit { color, frequency } => {
                let g = &self.scene.gi;
                let f = self.ao(p, n, scale(g.samples), g.maxdist, rng);
                (g.bright * f + g.dark * (1.0 - f)).mul_elem(color) * grit(p, n, frequency).0
            }
            Material::Diffuse { color } | Material::Shiny { color, .. } => {
                let g = &self.scene.gi;
                let f = self.ao(p, n, scale(g.samples), g.maxdist, rng);
                (g.bright * f + g.dark * (1.0 - f)).mul_elem(color) * self.opts.texture.factor(p, mat) + self.shiny(mat, p, d, n, depth, rng)
            }
            _ => v3(0.0, 0.0, 0.0),
        }
    }

    /// Transmissão até a fonte, incluindo o efeito do vidro colorido.
    fn transmittance(&self, mut o: V3, d: V3, mut remaining: f64) -> V3 {
        if !self.has_clear {
            return if self.accel.occluded(o, d, remaining) { v3(0.0, 0.0, 0.0) } else { v3(1.0, 1.0, 1.0) };
        }
        let mut f = v3(1.0, 1.0, 1.0);
        for _ in 0..32 {
            let Some(hit) = self.accel.closest(o, d) else {
                return f;
            };
            if hit.t >= remaining { return f; }
            match self.scene.materials[hit.mat as usize] {
                Material::Glass { color, .. } => {
                    // duas faces por cubo: meia tinta em cada
                    f = f.mul_elem(v3(color.x.sqrt(), color.y.sqrt(), color.z.sqrt()));
                    let p = o + d * hit.t;
                    let step = 1e-7 * (1.0 + p.max_abs());
                    remaining -= hit.t + step;
                    o = p + d * step;
                }
                _ => return v3(0.0, 0.0, 0.0),
            }
        }
        v3(0.0, 0.0, 0.0)
    }

    /// Iluminação com sol, céu e luz rebatida (caminho de luz com amostragem do sol em cada ponto).
    fn radiance(&self, l: &Light, o: V3, d: V3, rng: &mut Rng, bounce: u32, depth: u32) -> V3 {
        self.radiance_hit(l, o, d, rng, bounce, depth, self.accel.closest(o, d))
    }

    fn radiance_hit(&self, l: &Light, o: V3, d: V3, rng: &mut Rng, bounce: u32, depth: u32, hit: Option<Hit>) -> V3 {
        let Some(hit) = hit else {
            return if depth == 0 { self.camera_bg.map_or_else(|| l.sky(d), |bg| self.backdrop(d, bg)) } else { l.sky(d) };
        };
        let p = o + d * hit.t;
        let mat = &self.scene.materials[hit.mat as usize];
        if let Some(rays) = self.specular(mat, p, d, hit.n.norm(), depth, rng) {
            let mut c = v3(0.0, 0.0, 0.0);
            if depth < MAX_SPECULAR {
                for (o2, d2, f) in rays {
                    if f.x + f.y + f.z > 0.0 {
                        c = c + self.radiance(l, o2, d2, rng, bounce, depth + 1).mul_elem(f);
                    }
                }
            }
            return c;
        }
        let mut n = hit.n.norm();
        if n.dot(d) > 0.0 { n = -n; }
        let (factor, shading_normal) = match *mat {
            Material::Grit { frequency, .. } => grit(p, n, frequency),
            _ => (self.opts.texture.factor(p, mat), n),
        };
        let a = self.opts.texture.albedo(mat, factor);
        if a.x + a.y + a.z <= 0.0 && !matches!(mat, Material::Shiny { .. }) {
            return v3(0.0, 0.0, 0.0);
        }
        let eps = 1e-9 * (1.0 + p.max_abs());
        let origin = p + n * eps;
        let k = if bounce == 0 { ((l.samples as f64 * self.opts.ao_mul).round() as u32).max(1) } else { 1 };
        // Espiral de Fibonacci com rotação aleatória por ponto. Usa os mesmos
        // dois sorteios mesmo com várias amostras, preservando os raios indiretos.
        let radius = rng.next();
        let ph = std::f64::consts::TAU * rng.next();
        let direct = |dir: V3, cos_radius: f64, color: V3| {
            const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;
            let (su, sv) = basis(dir);
            let count = if cos_radius == 1.0 { 1 } else { k };
            let mut sum = v3(0.0, 0.0, 0.0);
            for i in 0..count {
                let ct = 1.0 - (i as f64 + radius) / count as f64 * (1.0 - cos_radius);
                let st = (1.0 - ct * ct).max(0.0).sqrt();
                let (sin, cos) = (ph + i as f64 * GOLDEN_ANGLE).sin_cos();
                let ldir = su * (cos * st) + sv * (sin * st) + dir * ct;
                let ndl = shading_normal.dot(ldir);
                if ndl > 0.0 {
                    sum = sum + self.transmittance(origin, ldir, f64::INFINITY) * ndl;
                }
            }
            color.mul_elem(sum / count as f64)
        };
        let mut acc = direct(l.sun_dir, l.sun_cos, l.sun);
        if let Some(fill) = l.fill {
            acc = acc + direct(fill.dir, fill.cos_radius, fill.color * fill.power);
        }
        // Artistic fills approximate indirect light. Do not feed them back into the bounce.
        if bounce == 0 {
            for &(dir, color) in &l.unshadowed {
                acc = acc + color * shading_normal.dot(dir).max(0.0);
            }
        }
        if let Some(point) = l.point {
            let delta = point.position - origin;
            let distance = delta.len();
            if distance > eps && point.power > 0.0 {
                // Amostra um disco voltado para o ponto sombreado. Raio zero dá sombra dura.
                let (u, v) = basis(delta / distance);
                let offset = (u * ph.cos() + v * ph.sin()) * (point.radius * radius.sqrt());
                let ray = delta + offset;
                let len = ray.len();
                let dir = ray / len;
                let cosine = shading_normal.dot(dir);
                if cosine > 0.0 {
                    let visibility = self.transmittance(origin, dir, len);
                    acc = acc + visibility * (cosine * point.power / (len * len));
                }
            }
        }
        // céu e rebatidas: vários raios no primeiro ponto, um nos seguintes
        let (bu, bv) = basis(n);
        let side = (k as f64).sqrt().floor().max(1.0) as u32;
        let strat = side * side;
        let mut ind = v3(0.0, 0.0, 0.0);
        for i in 0..k {
            let (mut xi, mut xj) = (rng.next(), rng.next());
            if i < strat {
                xi = ((i % side) as f64 + xi) / side as f64;
                xj = ((i / side) as f64 + xj) / side as f64;
            }
            let phi = 2.0 * std::f64::consts::PI * xi;
            let sin_t = xj.sqrt();
            let cos_t = (1.0 - xj).sqrt();
            let dir = bu * (phi.cos() * sin_t) + bv * (phi.sin() * sin_t) + n * cos_t;
            ind = ind
                + if bounce < l.bounces {
                    self.radiance(l, origin, dir, rng, bounce + 1, depth + 1)
                } else if self.accel.occluded(origin, dir, f64::INFINITY) {
                    v3(0.0, 0.0, 0.0)
                } else {
                    l.sky(dir)
                };
        }
        acc = acc + ind / k as f64;
        let diffuse = acc.mul_elem(a);
        // Um caminho de iluminação indireta já amostrou o lobo difuso.
        if bounce == 0 {
            diffuse + self.shiny(mat, p, d, n, depth, rng)
        } else {
            diffuse * l.bounce_gain
        }
    }

    /// Cor de uma amostra na posição contínua (sx, sy), y para baixo.
    fn sample(&self, sx: f64, sy: f64, rng: &mut Rng) -> (V3, f64) {
        let (w, h) = (self.opts.width as f64, self.opts.height as f64);
        let x = sx - self.opts.pixel_offset.0;
        let y = (h - 1.0) - (sy - self.opts.pixel_offset.1);
        let du = -self.cam.au + 2.0 * self.cam.au * x / (w - 1.0);
        let dv = -self.cam.av + 2.0 * self.cam.av * y / (h - 1.0);
        let mut d = (self.cam.u * du + self.cam.v * dv - self.cam.w).norm();
        let mut o = self.cam.eye;
        if let Some((radius, focus)) = self.lens {
            // lente fina: o ponto em foco fica no plano a `focus` da câmera
            let fp = o + d * (focus / d.dot(-self.cam.w));
            let r = radius * rng.next().sqrt();
            let a = 2.0 * std::f64::consts::PI * rng.next();
            o = o + self.cam.u * (r * a.cos()) + self.cam.v * (r * a.sin());
            d = (fp - o).norm();
        }
        let hit = self.accel.closest(o, d);
        // FogExp2 uses view-space Z at the first surface, including the studio
        // floor. Sky pixels and secondary rays keep their original colors.
        let mut fog = 0.;
        if let Some((density, _)) = self.opts.fog {
            let mut t = hit.as_ref().map_or(f64::INFINITY, |h| h.t);
            if let Some(z) = self.opts.floor {
                if d.z < -1e-8 { t = t.min((z - o.z) / d.z); }
            }
            if t.is_finite() {
                let x = density * t * d.dot(self.cam.w);
                fog = 1. - (-x*x).exp();
            }
        }
        let color = match &self.scene.light {
            Some(l) => self.radiance_hit(l, o, d, rng, 0, 0, hit),
            None => self.shade_hit(o, d, rng, 0, hit),
        };
        (color, fog)
    }
}

const MAX_SPECULAR: u32 = 12;

/// Mapeamento de tons da iluminação com sol (curva filmic ACES, aproximação de Narkowicz):
/// comprime as luzes fortes sem lavar os meios-tons.
fn tone(c: f64, light: &Light) -> f64 {
    let x = c * light.exposure;
    // Linear midtones like WebGL, with a smooth shoulder above 80% instead of clipping.
    if light.neutral_tones {
        return if x <= 0.8 { x } else { 1.0 - 0.04 / (x - 0.6) };
    }
    (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)
}

fn untone(y: f64, light: &Light) -> f64 {
    let exposure = light.exposure;
    if light.neutral_tones {
        let y = y.clamp(0.0, 0.98);
        return (if y <= 0.8 { y } else { 0.6 + 0.04 / (1.0 - y) }) / exposure;
    }
    let y = y.clamp(0.0, 0.98);
    let (a, b, c) = (2.51 - 2.43 * y, 0.03 - 0.59 * y, -0.14 * y);
    ((-b + (b * b - 4.0 * a * c).sqrt()) / (2.0 * a)) / exposure
}

/// Distância de foco automática: o que estiver no centro da imagem.
pub fn auto_focus(cam: &Camera, accel: &Accel) -> Option<f64> {
    let cb = CamBasis::new(cam);
    accel.closest(cb.eye, -cb.w).map(|h| h.t)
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

impl Image {
    /// Grão fotográfico após o mapeamento de tons. Mesmo desvio nos três canais,
    /// atenuado em sombras e altas luzes. A semente é independente da geometria.
    pub fn film_grain(&mut self, amount: f64) {
        let mut rng = Rng(0xcafedecaf);
        for pixel in self.rgb.chunks_exact_mut(3) {
            let y = (0.2126 * pixel[0] as f64 + 0.7152 * pixel[1] as f64
                + 0.0722 * pixel[2] as f64) / 255.;
            let noise = rng.next() + rng.next() + rng.next() - 1.5;
            let delta = (noise * amount * 48. * (4. * y * (1. - y))).round();
            for c in pixel {
                *c = (*c as f64 + delta).clamp(0., 255.) as u8;
            }
        }
    }
}

pub(crate) const TILE: i64 = 32;

pub(crate) fn context<'a>(scene: &'a Scene, cam: &Camera, accel: &'a Accel, opts: &'a RenderOpts) -> Ctx<'a> {
    let lens = scene.lens.map(|l| {
        let f = l.focus.or_else(|| auto_focus(cam, accel)).unwrap_or((cam.target - cam.eye).len());
        (l.radius, f)
    });
    let camera_bg = match (&scene.light, opts.light_bg) {
        // na tela sai tone(L): para mostrar o fundo pedido, L = untone(fundo)
        (Some(l), true) => Some(v3(
            untone(scene.background.x, l),
            untone(scene.background.y, l),
            untone(scene.background.z, l),
        )),
        _ => None,
    };
    let cam = CamBasis::new(cam);
    // viewer.js attaches the key to the camera. Its target stays at the world origin.
    let studio_key = opts.studio.then(|| (cam.eye - cam.u * 4. + cam.v * 7. + cam.w * 4.).norm());
    Ctx {
        studio_key,
        scene,
        accel,
        cam,
        opts,
        lens,
        has_clear: accel.has_clear(),
        camera_bg,
    }
}

// Both the native renderer and the browser use global pixel coordinates for
// sampling and the full filter border, independent of tile order.
pub(crate) fn tile_rgb(ctx: &Ctx<'_>, x0: i64, y0: i64) -> Vec<u8> {
    let opts = ctx.opts;
    let (w, h) = (opts.width as i64, opts.height as i64);
    const R: i64 = 2;
    let side = opts.aa_side.max(1) as i64;
    let light = ctx.scene.light.as_ref();
    let enc = |c: f64, fog: f64, tint: f64| {
        let c = match light {
            Some(e) => tone(c.max(0.0), e),
            None => c,
        };
        let c = c.clamp(0.0, 1.0);
        let c = if opts.srgb_output { linear_to_srgb(c) } else { c };
        let c = c + (tint - c) * fog;
        (c * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
    };
    let x1 = (x0 + TILE).min(w);
    let y1 = (y0 + TILE).min(h);
    // amostras dos pixels do bloco + borda do filtro
    let bx0 = (x0 - R).max(0);
    let by0 = (y0 - R).max(0);
    let bx1 = (x1 + R).min(w);
    let by1 = (y1 + R).min(h);
    let bw = (bx1 - bx0) as usize;
    let per = (side * side) as usize;
    let mut samples: Vec<(f64, f64, V3, f64)> = Vec::with_capacity(bw * (by1 - by0) as usize * per);
    for py in by0..by1 {
        for px in bx0..bx1 {
            let mut rng = Rng(hash((py as u64) << 32 | px as u64));
            for s in 0..per as i64 {
                let sx = px as f64 + ((s % side) as f64 + rng.next()) / side as f64;
                let sy = py as f64 + ((s / side) as f64 + rng.next()) / side as f64;
                let (c, fog) = ctx.sample(sx, sy, &mut rng);
                samples.push((sx, sy, c, fog));
            }
        }
    }
    let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 3) as usize);
    for py in y0..y1 {
        for px in x0..x1 {
            let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
            let mut acc = v3(0.0, 0.0, 0.0);
            let mut fog_sum = 0.;
            let mut wsum = 0.0;
            for ny in (py - R).max(by0)..(py + R + 1).min(by1) {
                for nx in (px - R).max(bx0)..(px + R + 1).min(bx1) {
                    let base = (((ny - by0) as usize) * bw + (nx - bx0) as usize) * per;
                    for &(sx, sy, c, fog) in &samples[base..base + per] {
                        let wgt = mitchell(sx - cx) * mitchell(sy - cy);
                        if wgt != 0.0 {
                            acc = acc + c * wgt;
                            fog_sum += fog * wgt;
                            wsum += wgt;
                        }
                    }
                }
            }
            let c = if wsum != 0.0 { acc / wsum } else { v3(0.0, 0.0, 0.0) };
            let tint = opts.fog.map_or(v3(0.,0.,0.), |(_, tint)| tint);
            let fog = if wsum != 0. { (fog_sum / wsum).clamp(0., 1.) } else { 0. };
            out.extend_from_slice(&[enc(c.x, fog, tint.x), enc(c.y, fog, tint.y), enc(c.z, fog, tint.z)]);
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
pub fn render(scene: &Scene, cam: &Camera, accel: &Accel, opts: &RenderOpts, progress: bool) -> Image {
    let ctx = context(scene, cam, accel, opts);
    let (w, h) = (opts.width as i64, opts.height as i64);
    let tiles: Vec<(i64, i64)> = (0..(h + TILE - 1) / TILE)
        .flat_map(|ty| (0..(w + TILE - 1) / TILE).map(move |tx| (tx * TILE, ty * TILE)))
        .collect();
    let done = AtomicUsize::new(0);
    let total = tiles.len();
    let results: Vec<((i64, i64), Vec<u8>)> = tiles
        .par_iter()
        .map(|&(x0, y0)| {
            let out = tile_rgb(&ctx, x0, y0);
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
    for ((x0, y0), out) in results {
        let stride = (TILE.min(w - x0) * 3) as usize;
        for (dy, row) in out.chunks_exact(stride).enumerate() {
            let offset = (((y0 + dy as i64) * w + x0) * 3) as usize;
            rgb[offset..offset + stride].copy_from_slice(row);
        }
    }
    Image {
        width: opts.width,
        height: opts.height,
        rgb,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_png(img: &Image, path: &std::path::Path) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), img.width, img.height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&img.rgb).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Prim;

    #[test]
    fn texture_is_repeatable_and_optional() {
        let p = v3(1.2, -0.5, 0.1);
        let texture = Some((0.6, 48.0));
        assert_eq!(surface_factor(p, None), 1.0);
        assert_eq!(surface_factor(p, texture), surface_factor(p, texture));
        assert_ne!(surface_factor(p, texture), surface_factor(p*2.0, texture));
    }

    #[test]
    fn concrete_has_finer_grain_on_both_tones() {
        let spread = |color: f64| {
            let mat = Material::Diffuse { color: v3(color, color, color) };
            let values = (0..128).map(|i| {
                let p = v3(i as f64 / 256., 0.21, 0.7);
                let value = Texture::Concrete.factor(p, &mat);
                assert_eq!(value, Texture::Concrete.factor(p, &mat));
                value
            }).collect::<Vec<_>>();
            values.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>()
        };
        let white = spread(0.86);
        assert!(white > 0.1 && spread(0.04) > 4. * white);
    }

    #[test]
    fn sunlit_white_concrete_preserves_grain_after_albedo_limit() {
        let white = Material::Diffuse { color: v3(1., 1., 1.) };
        let texture = Texture::Concrete;
        let mut range = (1.0_f64, 0.0_f64);
        for i in 0..128 {
            let factor = texture.factor(v3(i as f64 / 256., 0.21, 0.7), &white);
            let c = texture.albedo(&white, factor);
            assert!(c.x <= 0.9 && c.x == c.y && c.y == c.z);
            range = (range.0.min(c.x), range.1.max(c.x));
        }
        assert!(range.1 - range.0 > 0.04);
        assert_eq!(Texture::Plain.albedo(&white, 1.).x, 0.9);
    }

    #[test]
    fn grit_changes_shading_without_flipping_the_surface() {
        let n = v3(0., 0., 1.);
        let (tone, normal) = grit(v3(3., 2., 0.), n, 5.);
        assert_ne!(tone, 1.);
        assert!(normal.dot(n) > 0.9 && normal.dot(n) < 1.);
        assert!((normal.len() - 1.).abs() < 1e-10);
    }

    #[test]
    fn neutral_highlights_preserve_the_backdrop() {
        let mut light = Light::sunsky(v3(0.,0.,1.), v3(0.,0.,1.));
        light.neutral_tones = true;
        for y in [0., 0.45, 0.8, 0.9, 0.98] {
            assert!((tone(untone(y, &light), &light)-y).abs() < 1e-10);
        }
        assert!(tone(4., &light) < tone(5., &light));
    }

    #[test]
    fn gradient_follows_camera_and_ignores_texture() {
        let camera = Camera {
            eye: v3(-2., 0., 0.), target: v3(0., 0., 0.), up: v3(0., 1., 0.),
            fov: 45., aspect: 1.,
        };
        let mut scene = Scene::default();
        scene.background = v3(0.8, 0., 0.);
        let opts = RenderOpts {
            floor: None, aa_side: 3, ao_mul: 1., srgb_output: false,
            width: 9, height: 9, pixel_offset: (0., 0.), studio: false, fog: None, light_bg: true,
            texture: Texture::Noise(1.0, 15.0), bg_bottom: Some(v3(0., 0., 0.8)),
        };
        let (accel, _) = Accel::build(&scene);
        for light in [None, Some(Light::sunsky(camera.up, v3(0., 1., 0.)))] {
            scene.light = light;
            let rgb = render(&scene, &camera, &accel, &opts, false).rgb;
            assert!(rgb[12] > rgb[14]);
            assert!(rgb[228] < rgb[230]);
            assert!(rgb.chunks_exact(3).all(|px| px[1] == 0));
        }
    }

    #[test]
    fn grain_is_repeatable_neutral_and_preserves_black_and_white() {
        let sample = |amount| {
            let mut img = Image { width: 64, height: 1, rgb: [0,0,0, 255,255,255, 110,120,130, 128,128,128].repeat(16) };
            img.film_grain(amount);
            img.rgb
        };
        let pixels = sample(0.5);
        assert_eq!(pixels, sample(0.5));
        assert_ne!(pixels, sample(0.));
        for group in pixels.chunks_exact(12) {
            assert_eq!(&group[..6], &[0,0,0,255,255,255]);
            assert_eq!(group[8] - group[6], 20);
            assert_eq!(group[9], group[11]);
        }
    }

    #[test]
    fn shiny_retains_diffuse_and_reflects_background_and_sky() {
        let mut scene = Scene::default();
        let color = v3(0.2, 0.3, 0.4);
        scene.background = v3(1., 1., 1.);
        scene.materials.push(Material::Diffuse { color });
        scene.prims.push(Prim {
            shape: Shape::Sphere { c: v3(0., 0., 0.), r: 1. },
            mat: 0,
        });
        let camera = Camera {
            eye: v3(0., -3., 0.), target: v3(0., 0., 0.), up: v3(0., 0., 1.),
            fov: 4., aspect: 1.,
        };
        let opts = RenderOpts {
            floor: None, aa_side: 1, ao_mul: 1., srgb_output: false,
            width: 9, height: 9, pixel_offset: (0., 0.), studio: false, fog: None, light_bg: false, texture: Texture::Plain, bg_bottom: None,
        };
        let center = |s: &Scene| {
            let (accel, _) = Accel::build(s);
            render(s, &camera, &accel, &opts, false).rgb[120]
        };
        assert_eq!(center(&scene), 51);
        scene.materials[0] = Material::shiny(color, 0.5).unwrap();
        assert!((76..=77).contains(&center(&scene)));
        scene.light = Some(Light::sunsky(camera.up, v3(0., 0., 1.)));
        let glazed = center(&scene);
        scene.materials[0] = Material::Diffuse { color };
        assert!(glazed > center(&scene));
    }

    #[test]
    fn point_light_stops_shadow_rays_at_the_source() {
        let camera = Camera {
            eye: v3(0., -3., 0.), target: v3(0., 0., 0.), up: v3(0., 0., 1.),
            fov: 1., aspect: 1.,
        };
        let opts = RenderOpts {
            floor: None, aa_side: 1, ao_mul: 1., srgb_output: false,
            width: 9, height: 9, pixel_offset: (0., 0.), studio: false, fog: None, light_bg: false, texture: Texture::Plain, bg_bottom: None,
        };
        let center = |distance: f64, blocker: f64| {
            let mut scene = Scene::default();
            let black = v3(0., 0., 0.);
            let mut light = Light::sunsky(camera.up, camera.up);
            light.sun = black;
            light.zenith = black;
            light.horizon = black;
            light.ground = black;
            light.bounces = 0;
            let at = |t: f64| v3(t, -1. - t, 0.);
            light.point = Some(crate::scene::PointLight { position: at(distance), power: 2., radius: 0. });
            scene.light = Some(light);
            scene.materials.push(Material::Diffuse { color: v3(0.5, 0.5, 0.5) });
            for (c, r) in [(black, 1.), (at(blocker), 0.15)] {
                scene.prims.push(Prim { shape: Shape::Sphere { c, r }, mat: 0 });
            }
            let (accel, _) = Accel::build(&scene);
            render(&scene, &camera, &accel, &opts, false).rgb[120]
        };
        assert_eq!(center(1., 0.5), 0);
        assert!(center(1., 3.) > center(2., 3.));
        assert!(center(2., 3.) > 0);
    }

    #[test]
    fn floor_reflects_an_object_outside_the_camera_view() {
        let mut scene = Scene::default();
        scene.background = v3(1., 1., 1.);
        scene.materials.push(Material::AmbOcc {
            bright: v3(1., 0., 0.), dark: v3(1., 0., 0.), samples: 1, dist: 1.,
        });
        scene.prims.push(Prim {
            shape: Shape::Sphere { c: v3(0., 2., 2.), r: 0.7 },
            mat: 0,
        });
        let (accel, _) = Accel::build(&scene);
        let camera = Camera {
            eye: v3(0., -2., 2.), target: v3(0., 0., 0.), up: v3(0., 0., 1.),
            fov: 4., aspect: 1.,
        };
        let mut opts = RenderOpts {
            floor: None, aa_side: 2, ao_mul: 1., srgb_output: false,
            width: 9, height: 9, pixel_offset: (0., 0.), studio: false, fog: None, light_bg: false, texture: Texture::Plain, bg_bottom: None,
        };
        let plain = render(&scene, &camera, &accel, &opts, false);
        assert!(plain.rgb.iter().all(|&v| v == 255));
        opts.floor = Some(0.);
        let reflected = render(&scene, &camera, &accel, &opts, false);
        let center = &reflected.rgb[120..123];
        assert!(center[0] > center[1] && center[1] == center[2]);
    }
}
