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
    Grit { color: V3, frequency: f64 },
    /// Shiny Diffuse do Sunflow: base difusa mais reflexão com Fresnel.
    Shiny { color: V3, refl: f64 },
    /// Objeto sem shader válido: sai preto.
    Black,
    /// Shader `glass` do Sunflow: refrata com índice `eta`; `color` tinge a luz que atravessa.
    Glass { color: V3, eta: f64 },
    /// Shader `mirror` do Sunflow: reflete, multiplicando por `color`.
    Mirror { color: V3 },
}

impl Material {
    /// Cor difusa usada pela iluminação com sol e céu (o `bright` do amb-occ vira o albedo).
    pub fn albedo(&self, factor: f64, peak: f64) -> V3 {
        let c = match *self {
            Material::AmbOcc { bright, .. } => bright,
            Material::Diffuse { color } | Material::Grit { color, .. } | Material::Shiny { color, .. } => color,
            _ => v3(0.0, 0.0, 0.0),
        };
        // Reserva margem para os picos da textura antes de modular a cor.
        // Assim o limite de 0.9 não uniformiza o concreto branco.
        let m = c.x.max(c.y).max(c.z) * factor.max(peak);
        if m > 0.9 { c * (0.9 / m) * factor } else { c * factor }
    }

    pub fn shiny(color: V3, refl: f64) -> Result<Self, String> {
        if !(0.0..=1.0).contains(&refl) {
            return Err("shiny requer reflexão entre 0 e 1".into());
        }
        Ok(Self::Shiny { color, refl })
    }

    pub fn is_transparent(&self) -> bool {
        matches!(self, Material::Glass { .. })
    }

    /// Cor do material em 8 bits como o script a definiu (para `--material #rrggbb=...`).
    pub fn hex(&self) -> Option<[u8; 3]> {
        let to8 = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        match *self {
            Material::AmbOcc { bright, .. } => Some([to8(bright.x), to8(bright.y), to8(bright.z)]),
            Material::Diffuse { color } | Material::Grit { color, .. } | Material::Shiny { color, .. } => Some([
                to8(linear_to_srgb(color.x)),
                to8(linear_to_srgb(color.y)),
                to8(linear_to_srgb(color.z)),
            ]),
            _ => None,
        }
    }
}

/// Iluminação com sol e céu (como a luz `sunsky` do Sunflow, simplificada) e luz rebatida.
#[derive(Clone, Debug)]
pub struct Light {
    /// "Para cima" do céu.
    pub up: V3,
    /// Direção para o sol (normalizada).
    pub sun_dir: V3,
    /// Cor e força do sol.
    pub sun: V3,
    /// Cosseno do raio angular do disco do sol (sombras suaves).
    pub sun_cos: f64,
    /// Segunda fonte: direção, potência e cosseno do raio angular.
    pub fill: Option<FillLight>,
    /// Preenchimentos sem sombra no primeiro ponto difuso.
    pub unshadowed: Vec<(V3, V3)>,
    /// Ganho aplicado por rebatida difusa, sem alterar a luz direta.
    pub bounce_gain: f64,
    pub neutral_tones: bool,
    pub point: Option<PointLight>,
    pub zenith: V3,
    pub horizon: V3,
    pub ground: V3,
    /// Rebatidas difusas depois do primeiro ponto.
    pub bounces: u32,
    /// Amostras por disco direcional e para a luz indireta no primeiro ponto difuso.
    pub samples: u32,
    pub exposure: f64,
}

/// "#rrggbb" (como na tela) para linear; só para constantes válidas.
pub fn hex(s: &str) -> V3 {
    let h = s.trim_start_matches('#');
    let p = |i: usize| srgb_to_linear(u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64 / 255.0);
    v3(p(0), p(2), p(4))
}

#[derive(Clone, Copy, Debug)]
pub struct FillLight {
    pub color: V3,
    pub dir: V3,
    pub power: f64,
    pub cos_radius: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: V3,
    pub power: f64,
    pub radius: f64,
}

impl Light {
    /// Sol e céu com as cores padrão.
    pub fn sunsky(up: V3, sun_dir: V3) -> Light {
        Light {
            up: up.norm(),
            sun_dir: sun_dir.norm(),
            fill: None,
            unshadowed: Vec::new(),
            bounce_gain: 1.0,
            neutral_tones: false,
            point: None,
            sun: hex("#fff0d8") * 3.0,
            sun_cos: (3.0f64.to_radians() * 0.5).cos(),
            zenith: hex("#7fa8e6"),
            horizon: hex("#cfdaec"),
            ground: hex("#8a8580"),
            bounces: 2,
            samples: 16,
            exposure: 0.6,
        }
    }

    pub fn sky(&self, d: V3) -> V3 {
        let t = d.dot(self.up);
        if t >= 0.0 {
            let k = t.sqrt();
            self.horizon * (1.0 - k) + self.zenith * k
        } else {
            let k = (-t).sqrt().min(1.0);
            self.horizon * (1.0 - k) + self.ground * k
        }
    }
}

/// Lente fina (câmera `thinlens` do Sunflow): raio da abertura e distância de foco
/// (None: foca no que estiver no centro da imagem).
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub radius: f64,
    pub focus: Option<f64>,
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
    pub light: Option<Light>,
    pub lens: Option<Lens>,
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
            light: None,
            lens: None,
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
