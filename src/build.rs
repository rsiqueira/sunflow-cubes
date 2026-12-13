//! Converte os objetos do Structure Synth em cena de render (com a semântica do template
//! "Sunflow-Colored": caixa = amb-occ com a cor do objeto; esfera = diffuse sRGB) e escolhe câmera.

use crate::es::{Obj, PrimKind, ViewSettings};
use crate::math::{v3, M4, V3};
use crate::scene::{srgb_to_linear, Camera, Material, Prim, Scene, Shape};
use std::collections::HashMap;

pub struct ConvertOpts {
    /// Desenha "grid" como arestas finas (o template do Sunflow ignorava grids).
    pub grids: bool,
    pub grid_width: f64,
    pub ao_samples: u32,
    pub ao_dist: f64,
}

pub fn objects_to_scene(objs: &[Obj], opts: &ConvertOpts, warnings: &mut Vec<String>) -> Scene {
    let mut sc = Scene::default();
    sc.materials.push(Material::Black);
    let mut mat_cache: HashMap<(u64, u64, u64, bool), usize> = HashMap::new();
    let mut mat_for = |rgb: V3, diffuse: bool, sc: &mut Scene| -> usize {
        let key = (rgb.x.to_bits(), rgb.y.to_bits(), rgb.z.to_bits(), diffuse);
        *mat_cache.entry(key).or_insert_with(|| {
            sc.materials.push(if diffuse {
                Material::Diffuse {
                    color: v3(srgb_to_linear(rgb.x), srgb_to_linear(rgb.y), srgb_to_linear(rgb.z)),
                }
            } else {
                Material::AmbOcc {
                    bright: rgb,
                    dark: v3(0.0, 0.0, 0.0),
                    samples: opts.ao_samples,
                    dist: opts.ao_dist,
                }
            });
            sc.materials.len() - 1
        })
    };
    let mut ignored: HashMap<&'static str, usize> = HashMap::new();
    for o in objs {
        match o.kind {
            PrimKind::Box => {
                let mat = mat_for(o.rgb, false, &mut sc);
                sc.prims.push(Prim {
                    shape: Shape::Box { m: o.matrix },
                    mat,
                });
            }
            PrimKind::Sphere => {
                let c = o.matrix.point(v3(0.5, 0.5, 0.5));
                let c2 = o.matrix.point(v3(0.5, 0.5, 0.0));
                let mat = mat_for(o.rgb, true, &mut sc);
                sc.prims.push(Prim {
                    shape: Shape::Sphere { c, r: (c - c2).len() },
                    mat,
                });
            }
            PrimKind::Grid if opts.grids => {
                let mat = mat_for(o.rgb, false, &mut sc);
                let w = opts.grid_width;
                for axis in 0..3 {
                    for a in [0.0, 1.0] {
                        for b in [0.0, 1.0] {
                            // aresta ao longo de `axis`, nas posições a,b dos outros dois eixos
                            let mut s = [w, w, w];
                            let mut t = [0.0; 3];
                            s[axis] = 1.0 + w;
                            t[axis] = -w * 0.5;
                            let (o1, o2) = ((axis + 1) % 3, (axis + 2) % 3);
                            t[o1] = a - w * 0.5;
                            t[o2] = b - w * 0.5;
                            let local = M4::translation(t[0], t[1], t[2]).mul(&M4::scale(s[0], s[1], s[2]));
                            sc.prims.push(Prim {
                                shape: Shape::Box { m: o.matrix.mul(&local) },
                                mat,
                            });
                        }
                    }
                }
            }
            PrimKind::Grid => *ignored.entry("grid").or_default() += 1,
            PrimKind::Cylinder => *ignored.entry("cylinder").or_default() += 1,
            PrimKind::Mesh => *ignored.entry("mesh").or_default() += 1,
            PrimKind::Line => *ignored.entry("line").or_default() += 1,
            PrimKind::Dot => *ignored.entry("dot").or_default() += 1,
            PrimKind::Triangle => {
                if let Some(t) = o.tri {
                    sc.meshes.push(vec![t]);
                    let mat = mat_for(o.rgb, false, &mut sc);
                    sc.prims.push(Prim {
                        shape: Shape::Mesh {
                            m: o.matrix,
                            mesh: sc.meshes.len() - 1,
                        },
                        mat,
                    });
                }
            }
            PrimKind::Template => {}
        }
    }
    for (k, n) in ignored {
        warnings.push(format!("{} primitivas '{}' ignoradas (o template do Sunflow também não as desenhava)", n, k));
    }
    sc
}

/// Câmera do Structure Synth exportada para o Sunflow (EngineWidget + TemplateRenderer):
/// modelview = T(translation) S(scale) R T(-pivot); posição = centro do plano near (5), alvo = centro
/// do plano far (60), fov = 29 * aspecto.
pub fn ss_camera(view: &ViewSettings, aspect: f64) -> Camera {
    let tr = view.translation.unwrap_or(v3(0.0, 0.0, -20.0));
    let scale = view.scale.unwrap_or(0.4);
    let rot = view.rotation.unwrap_or(M4::IDENTITY);
    let pivot = view.pivot.unwrap_or(v3(0.0, 0.0, 0.0));
    let mv = M4::translation(tr.x, tr.y, tr.z)
        .mul(&M4::scale(scale, scale, scale))
        .mul(&rot)
        .mul(&M4::translation(-pivot.x, -pivot.y, -pivot.z));
    let inv = mv.inverse_affine().unwrap_or(M4::IDENTITY);
    let (near, far) = (5.0, 60.0);
    let eye = inv.point(v3(0.0, 0.0, -near));
    let target = inv.point(v3(0.0, 0.0, -far));
    let up = inv.vector(v3(0.0, 1.0, 0.0)).norm();
    Camera {
        eye,
        target,
        up,
        fov: 29.0 * aspect,
        aspect,
    }
}

pub struct AutoView {
    pub azimuth: f64,
    pub elevation: f64,
    pub zoom: f64,
}

/// Enquadra a estrutura automaticamente. Pisos gigantes (caixas com lado > 50) não contam no
/// enquadramento, mas definem o "para cima": o eixo fino do piso, apontando para os objetos.
pub fn auto_camera(scene: &Scene, aspect: f64, av: &AutoView) -> Camera {
    let mut lo = v3(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut hi = -lo;
    let mut floor: Option<M4> = None;
    let mut floor_size = 0.0;
    for p in &scene.prims {
        let (pmin, pmax, big) = match &p.shape {
            Shape::Box { m } | Shape::Mesh { m, .. } => {
                let mut a = v3(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut b = -a;
                for i in 0..8 {
                    let c = v3((i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64);
                    let q = m.point(c);
                    a = a.min(q);
                    b = b.max(q);
                }
                let size = m.col(0).len().max(m.col(1).len()).max(m.col(2).len());
                if size > 50.0 && size > floor_size {
                    floor_size = size;
                    floor = Some(*m);
                }
                (a, b, size > 50.0)
            }
            Shape::Sphere { c, r } => (*c - v3(*r, *r, *r), *c + v3(*r, *r, *r), *r > 25.0),
        };
        if !big {
            lo = lo.min(pmin);
            hi = hi.max(pmax);
        }
    }
    if !lo.x.is_finite() {
        lo = v3(-1.0, -1.0, -1.0);
        hi = v3(1.0, 1.0, 1.0);
    }
    let center = (lo + hi) * 0.5;
    let radius = ((hi - lo) * 0.5).len().max(1e-6);
    let up = match floor {
        Some(m) => {
            let cols = [m.col(0), m.col(1), m.col(2)];
            let k = (0..3).min_by(|&a, &b| cols[a].len().total_cmp(&cols[b].len())).unwrap();
            let axis = cols[k].norm();
            let fc = m.point(v3(0.5, 0.5, 0.5));
            if (center - fc).dot(axis) >= 0.0 {
                axis
            } else {
                -axis
            }
        }
        None => v3(0.0, 1.0, 0.0),
    };
    let h1 = {
        let cand = if up.x.abs() < 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 0.0, 1.0) };
        (cand - up * cand.dot(up)).norm()
    };
    let h2 = up.cross(h1);
    let (az, el) = (av.azimuth.to_radians(), av.elevation.to_radians());
    let dir = (h1 * (el.cos() * az.cos()) + h2 * (el.cos() * az.sin()) + up * el.sin()).norm();
    let fov_h: f64 = 50.0;
    let half_h = (fov_h.to_radians() * 0.5).tan();
    let half_v = half_h / aspect;
    let half = half_h.min(half_v);
    let dist = radius / (half.atan().sin()) * 1.02 / av.zoom.max(1e-3);
    Camera {
        eye: center + dir * dist,
        target: center,
        up,
        fov: fov_h,
        aspect,
    }
}
