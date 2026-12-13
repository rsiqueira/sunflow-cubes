//! Cena neutra: o que o leitor de .sc e o interpretador de .es produzem e o renderizador consome.

use crate::math::{v3, M4, V3};

#[derive(Clone, Debug)]
pub struct Camera {
    pub eye: V3,
    pub target: V3,
    pub up: V3,
    /// Campo de visão horizontal em graus (convenção do Sunflow).
    pub fov: f64,
    /// Proporção usada pela lente; o Sunflow não a ajusta à resolução.
    pub aspect: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Material {
    /// Shader `amb-occ` do Sunflow: mistura bright/dark pela fração do hemisfério livre.
    AmbOcc {
        bright: V3,
        dark: V3,
        samples: u32,
        dist: f64,
    },
    /// Shader `diffuse`: cor * oclusão global (gi ambocc).
    Diffuse { color: V3 },
    /// Objeto sem shader válido: sai preto.
    Black,
}

#[derive(Clone, Debug)]
pub enum Shape {
    /// Cubo unitário [0,1]^3 transformado por uma matriz afim.
    Box { m: M4 },
    /// Malha qualquer (em espaço local) transformada por uma matriz afim.
    Mesh { m: M4, mesh: usize },
    Sphere { c: V3, r: f64 },
}

#[derive(Clone, Debug)]
pub struct Prim {
    pub shape: Shape,
    pub mat: usize,
}

#[derive(Clone, Debug)]
pub struct Gi {
    pub bright: V3,
    pub dark: V3,
    pub samples: u32,
    pub maxdist: f64,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub width: u32,
    pub height: u32,
    pub camera: Option<Camera>,
    pub background: V3,
    pub gi: Gi,
    pub materials: Vec<Material>,
    pub meshes: Vec<Vec<[V3; 3]>>,
    pub prims: Vec<Prim>,
    /// Céu com gradiente (não existe no Sunflow): direção "para cima" e quanto o horizonte/baixo
    /// escurece (0 = AO uniforme, como no Sunflow).
    pub sky: Option<(V3, f64)>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            width: 640,
            height: 480,
            camera: None,
            background: v3(0.0, 0.0, 0.0),
            gi: Gi {
                bright: v3(1.0, 1.0, 1.0),
                dark: v3(0.0, 0.0, 0.0),
                samples: 64,
                maxdist: 3.0,
            },
            materials: Vec::new(),
            meshes: Vec::new(),
            prims: Vec::new(),
            sky: None,
        }
    }
}

/// Converte um componente sRGB (não linear) para linear, como o "sRGB nonlinear" do Sunflow.
pub fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
