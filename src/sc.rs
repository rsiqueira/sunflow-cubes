//! Leitor do formato de cena do Sunflow (.sc), no subconjunto usado pelas cenas exportadas pelo
//! Structure Synth: image, gi, camera pinhole, shaders amb-occ/diffuse, background, generic-mesh,
//! sphere e instance. O resto é pulado com aviso.

use crate::math::{v3, M4, V3};
use crate::scene::{srgb_to_linear, Camera, Material, Prim, Scene, Shape};
use std::collections::HashMap;

struct Tokens {
    toks: Vec<String>,
    pos: usize,
}

impl Tokens {
    fn new(src: &str) -> Tokens {
        let mut toks = Vec::new();
        for line in src.lines() {
            let mut chars = line.chars().peekable();
            let mut cur = String::new();
            while let Some(c) = chars.next() {
                if c == '%' || c == '#' {
                    break;
                }
                if c == '"' {
                    if !cur.is_empty() {
                        toks.push(std::mem::take(&mut cur));
                    }
                    let mut s = String::from("\"");
                    for d in chars.by_ref() {
                        if d == '"' {
                            break;
                        }
                        s.push(d);
                    }
                    toks.push(s);
                } else if c == '{' || c == '}' {
                    if !cur.is_empty() {
                        toks.push(std::mem::take(&mut cur));
                    }
                    toks.push(c.to_string());
                } else if c.is_whitespace() {
                    if !cur.is_empty() {
                        toks.push(std::mem::take(&mut cur));
                    }
                } else {
                    cur.push(c);
                }
            }
            if !cur.is_empty() {
                toks.push(cur);
            }
        }
        Tokens { toks, pos: 0 }
    }

    fn peek(&self) -> Option<&str> {
        self.toks.get(self.pos).map(|s| s.as_str())
    }
    fn next(&mut self) -> Result<String, String> {
        let t = self
            .toks
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "fim inesperado do arquivo".to_string())?;
        self.pos += 1;
        Ok(t)
    }
    fn next_word(&mut self) -> Result<String, String> {
        // Nomes podem vir entre aspas.
        let t = self.next()?;
        Ok(t.strip_prefix('"').map(|s| s.to_string()).unwrap_or(t))
    }
    fn accept(&mut self, s: &str) -> bool {
        if self.peek().map(|t| t.eq_ignore_ascii_case(s)).unwrap_or(false) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), String> {
        let t = self.next()?;
        if t.eq_ignore_ascii_case(s) {
            Ok(())
        } else {
            Err(format!("esperava '{}', achei '{}'", s, t))
        }
    }
    fn f(&mut self) -> Result<f64, String> {
        let t = self.next()?;
        t.parse::<f64>()
            .map_err(|_| format!("esperava número, achei '{}'", t))
    }
    fn i(&mut self) -> Result<i64, String> {
        Ok(self.f()? as i64)
    }
    fn v(&mut self) -> Result<V3, String> {
        Ok(v3(self.f()?, self.f()?, self.f()?))
    }
    fn is_number_next(&self) -> bool {
        self.peek()
            .map(|t| t.parse::<f64>().is_ok())
            .unwrap_or(false)
    }
    /// Pula um bloco { ... } (o '{' ainda não consumido).
    fn skip_block(&mut self) -> Result<(), String> {
        self.expect("{")?;
        let mut depth = 1;
        while depth > 0 {
            let t = self.next()?;
            if t == "{" {
                depth += 1;
            } else if t == "}" {
                depth -= 1;
            }
        }
        Ok(())
    }
    /// Cor: "r g b" (linear) ou { "sRGB nonlinear" r g b } / { "sRGB linear" r g b }.
    fn color(&mut self) -> Result<V3, String> {
        if self.accept("{") {
            let space = self.next_word()?.to_lowercase();
            let c = self.v()?;
            self.expect("}")?;
            if space.contains("nonlinear") {
                Ok(v3(
                    srgb_to_linear(c.x),
                    srgb_to_linear(c.y),
                    srgb_to_linear(c.z),
                ))
            } else {
                Ok(c)
            }
        } else {
            self.v()
        }
    }
    fn matrix(&mut self) -> Result<M4, String> {
        if self.accept("col") {
            let mut v = [0.0; 16];
            for x in v.iter_mut() {
                *x = self.f()?;
            }
            return Ok(M4::from_col_major(&v));
        }
        if self.accept("row") {
            let mut v = [0.0; 16];
            for x in v.iter_mut() {
                *x = self.f()?;
            }
            return Ok(M4::from_row_major(&v));
        }
        self.expect("{")?;
        let mut m = M4::IDENTITY;
        loop {
            let t = self.next()?.to_lowercase();
            let op = match t.as_str() {
                "}" => break,
                "translate" => {
                    let p = self.v()?;
                    M4::translation(p.x, p.y, p.z)
                }
                "rotatex" => M4::rotation(v3(1.0, 0.0, 0.0), self.f()?.to_radians()),
                "rotatey" => M4::rotation(v3(0.0, 1.0, 0.0), self.f()?.to_radians()),
                "rotatez" => M4::rotation(v3(0.0, 0.0, 1.0), self.f()?.to_radians()),
                "rotate" => {
                    let a = self.v()?;
                    M4::rotation(a, self.f()?.to_radians())
                }
                "scaleu" => {
                    let s = self.f()?;
                    M4::scale(s, s, s)
                }
                "scale" => {
                    let p = self.v()?;
                    M4::scale(p.x, p.y, p.z)
                }
                "col" | "row" => {
                    let mut v = [0.0; 16];
                    for x in v.iter_mut() {
                        *x = self.f()?;
                    }
                    if t == "col" {
                        M4::from_col_major(&v)
                    } else {
                        M4::from_row_major(&v)
                    }
                }
                other => return Err(format!("transformação desconhecida: {}", other)),
            };
            m = op.mul(&m);
        }
        Ok(m)
    }
}

/// Malha é o cubo unitário do Structure Synth? Então vira Shape::Box (interseção exata e barata).
fn is_unit_cube(points: &[V3], tris: &[[usize; 3]]) -> bool {
    if points.len() != 8 || tris.len() != 12 {
        return false;
    }
    let mut seen = [false; 8];
    for p in points {
        let ok = |c: f64| c == 0.0 || c == 1.0;
        if !(ok(p.x) && ok(p.y) && ok(p.z)) {
            return false;
        }
        let idx = (p.x as usize) | (p.y as usize) << 1 | (p.z as usize) << 2;
        if seen[idx] {
            return false;
        }
        seen[idx] = true;
    }
    true
}

enum Geom {
    Cube,
    Mesh(usize),
    Sphere(V3, f64),
}

pub struct ScOutput {
    pub scene: Scene,
    pub warnings: Vec<String>,
}

pub fn parse(src: &str) -> Result<ScOutput, String> {
    let mut t = Tokens::new(src);
    let mut sc = Scene::default();
    let mut warnings: Vec<String> = Vec::new();
    let warn = |w: String, warnings: &mut Vec<String>| {
        if !warnings.contains(&w) {
            warnings.push(w);
        }
    };
    let mut shaders: HashMap<String, usize> = HashMap::new();
    let mut geoms: HashMap<String, Geom> = HashMap::new();
    let mut camera_parts: (Option<V3>, Option<V3>, Option<V3>, f64, f64) =
        (None, None, None, 45.0, 4.0 / 3.0);
    let mut have_camera = false;
    let mut lens: (Option<f64>, Option<f64>) = (None, None);
    sc.materials.push(Material::Black); // 0: shader ausente

    let lookup_shader = |name: &str, shaders: &HashMap<String, usize>| -> usize {
        shaders.get(name).copied().unwrap_or(0)
    };

    while let Some(tok) = t.peek() {
        let tok = tok.to_lowercase();
        t.pos += 1;
        match tok.as_str() {
            "image" => {
                t.expect("{")?;
                loop {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "}" => break,
                        "resolution" => {
                            sc.width = t.i()? as u32;
                            sc.height = t.i()? as u32;
                        }
                        "aa" => {
                            t.i()?;
                            t.i()?;
                        }
                        "samples" | "contrast" | "jitter" | "filter" | "cache" => {
                            t.next()?;
                        }
                        other => warn(format!("image: opção ignorada '{}'", other), &mut warnings),
                    }
                }
            }
            "gi" => {
                t.expect("{")?;
                loop {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "}" => break,
                        "type" => {
                            let ty = t.next()?.to_lowercase();
                            if ty != "ambocc" {
                                warn(format!("gi '{}' tratado como ambocc", ty), &mut warnings);
                            }
                        }
                        "bright" => sc.gi.bright = t.color()?,
                        "dark" => sc.gi.dark = t.color()?,
                        "samples" => sc.gi.samples = t.i()? as u32,
                        "maxdist" => sc.gi.maxdist = t.f()?,
                        other => {
                            warn(format!("gi: opção ignorada '{}'", other), &mut warnings);
                            if t.is_number_next() {
                                t.next()?;
                            }
                        }
                    }
                }
            }
            "accel" | "filter" => {
                t.next()?;
            }
            "bucket" => {
                t.next()?;
                t.next()?;
            }
            "light" => {
                while t.peek().map(|s| s != "{").unwrap_or(false) {
                    t.next()?;
                }
                t.expect("{")?;
                let (mut ty, mut up, mut sundir) = (String::new(), v3(0.0, 0.0, 1.0), None);
                let mut samples = None;
                let mut depth = 1;
                while depth > 0 {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "{" => depth += 1,
                        "}" => depth -= 1,
                        "type" if depth == 1 => ty = t.next()?.to_lowercase(),
                        "up" if depth == 1 => up = t.v()?,
                        "sundir" if depth == 1 => sundir = Some(t.v()?),
                        "samples" if depth == 1 => samples = Some(t.i()? as u32),
                        _ => {}
                    }
                }
                match (ty.as_str(), sundir) {
                    ("sunsky", Some(sd)) => {
                        let mut l = crate::scene::Light::sunsky(up, sd);
                        if let Some(n) = samples {
                            l.samples = n.max(1);
                        }
                        sc.light = Some(l);
                    }
                    _ => warn(format!("luz '{}' ignorada (só sunsky)", ty), &mut warnings),
                }
            }
            "photons" | "trace-depths" | "caustics" | "options" | "modifier" => {
                warn(format!("bloco '{}' ignorado", tok), &mut warnings);
                // "light" e afins podem ter nome antes do bloco
                while t.peek().map(|s| s != "{").unwrap_or(false) {
                    t.next()?;
                }
                t.skip_block()?;
            }
            "include" => {
                let f = t.next_word()?;
                warn(format!("include ignorado: {}", f), &mut warnings);
            }
            "camera" => {
                t.expect("{")?;
                have_camera = true;
                loop {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "}" => break,
                        "type" => {
                            let ty = t.next()?.to_lowercase();
                            if ty != "pinhole" && ty != "thinlens" {
                                warn(format!("câmera '{}' tratada como pinhole", ty), &mut warnings);
                            }
                        }
                        "eye" => camera_parts.0 = Some(t.v()?),
                        "target" => camera_parts.1 = Some(t.v()?),
                        "up" => camera_parts.2 = Some(t.v()?),
                        "fov" => camera_parts.3 = t.f()?,
                        "aspect" => camera_parts.4 = t.f()?,
                        "shift" => {
                            t.f()?;
                            t.f()?;
                        }
                        "lensr" => lens.0 = Some(t.f()?),
                        "fdist" => lens.1 = Some(t.f()?),
                        "sides" | "rotation" => {
                            t.f()?;
                        }
                        other => warn(format!("câmera: opção ignorada '{}'", other), &mut warnings),
                    }
                }
            }
            "background" => {
                t.expect("{")?;
                t.expect("color")?;
                sc.background = t.color()?;
                t.expect("}")?;
            }
            "shader" => {
                t.expect("{")?;
                t.expect("name")?;
                let name = t.next_word()?;
                t.expect("type")?;
                let ty = t.next()?.to_lowercase();
                let mut bright = v3(1.0, 1.0, 1.0);
                let mut dark = v3(0.0, 0.0, 0.0);
                let mut samples = 32u32;
                let mut dist = 0.0;
                let mut diff = v3(0.8, 0.8, 0.8);
                let mut eta = 1.5;
                let mut shiny = 0.5;
                let mut diff_given = false;
                let mut refl = v3(1.0, 1.0, 1.0);
                let mut depth = 1;
                while depth > 0 {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "{" => depth += 1,
                        "}" => depth -= 1,
                        "bright" if depth == 1 => bright = t.color()?,
                        "dark" if depth == 1 => dark = t.color()?,
                        "samples" if depth == 1 => samples = t.i()? as u32,
                        "dist" | "maxdist" if depth == 1 => dist = t.f()?,
                        "eta" if depth == 1 => eta = t.f()?,
                        "refl" if depth == 1 && ty == "shiny" => shiny = t.f()?,
                        "texture" if depth == 1 && ty == "shiny" => return Err("shiny com textura não suportado".into()),
                        "refl" if depth == 1 && ty == "mirror" => refl = t.color()?,
                        "diff" | "color" if depth == 1 => {
                            if t.peek() == Some("{") || t.is_number_next() {
                                diff = t.color()?;
                                diff_given = true;
                            }
                        }
                        _ => {}
                    }
                }
                let mat = match ty.as_str() {
                    "amb-occ" | "ambient_occlusion" => Material::AmbOcc {
                        bright,
                        dark,
                        samples: samples.max(1),
                        dist: if dist <= 0.0 { f64::INFINITY } else { dist },
                    },
                    "shiny" => Material::shiny(diff, shiny)?,
                    "diffuse" => Material::Diffuse { color: diff },
                    "glass" => Material::Glass { color: if diff_given { diff } else { v3(1.0, 1.0, 1.0) }, eta },
                    "mirror" => Material::Mirror { color: refl },
                    other => {
                        warn(format!("shader '{}' aproximado como difuso", other), &mut warnings);
                        Material::Diffuse { color: diff }
                    }
                };
                sc.materials.push(mat);
                shaders.insert(name, sc.materials.len() - 1);
            }
            "object" => {
                t.expect("{")?;
                let mut shader_name: Option<String> = None;
                let mut transform: Option<M4> = None;
                let mut noinstance = false;
                // cabeçalho até "type"
                loop {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "noinstance" => noinstance = true,
                        "shader" => shader_name = Some(t.next_word()?),
                        "shaders" => {
                            let n = t.i()?;
                            for j in 0..n {
                                let s = t.next_word()?;
                                if j == 0 {
                                    shader_name = Some(s);
                                }
                            }
                        }
                        "modifier" => {
                            t.next_word()?;
                        }
                        "modifiers" => {
                            let n = t.i()?;
                            for _ in 0..n {
                                t.next_word()?;
                            }
                        }
                        "transform" => transform = Some(t.matrix()?),
                        "accel" => {
                            t.next()?;
                        }
                        "type" => break,
                        other => return Err(format!("object: '{}' inesperado", other)),
                    }
                }
                let ty = t.next()?.to_lowercase();
                let mut name: Option<String> = None;
                if t.accept("name") {
                    name = Some(t.next_word()?);
                }
                let geom = match ty.as_str() {
                    "generic-mesh" => {
                        t.expect("points")?;
                        let n = t.i()? as usize;
                        let mut pts = Vec::with_capacity(n);
                        for _ in 0..n {
                            pts.push(t.v()?);
                        }
                        t.expect("triangles")?;
                        let n = t.i()? as usize;
                        let mut tris = Vec::with_capacity(n);
                        for _ in 0..n {
                            tris.push([t.i()? as usize, t.i()? as usize, t.i()? as usize]);
                        }
                        // normals / uvs / face_shaders
                        loop {
                            match t.peek().map(|s| s.to_lowercase()) {
                                Some(ref s) if s == "normals" || s == "uvs" => {
                                    t.next()?;
                                    let mode = t.next()?.to_lowercase();
                                    let per = if s == "normals" { 3 } else { 2 };
                                    let count = match mode.as_str() {
                                        "none" => 0,
                                        "vertex" => pts.len() * per,
                                        "facevarying" => tris.len() * 3 * per,
                                        _ => 0,
                                    };
                                    for _ in 0..count {
                                        t.f()?;
                                    }
                                }
                                Some(ref s) if s == "face_shaders" => {
                                    t.next()?;
                                    for _ in 0..tris.len() {
                                        t.i()?;
                                    }
                                }
                                _ => break,
                            }
                        }
                        t.expect("}")?;
                        if is_unit_cube(&pts, &tris) {
                            Some(Geom::Cube)
                        } else {
                            let mesh: Vec<[V3; 3]> =
                                tris.iter().map(|tr| [pts[tr[0]], pts[tr[1]], pts[tr[2]]]).collect();
                            sc.meshes.push(mesh);
                            Some(Geom::Mesh(sc.meshes.len() - 1))
                        }
                    }
                    "sphere" => {
                        let mut c = v3(0.0, 0.0, 0.0);
                        let mut r = 1.0;
                        loop {
                            let k = t.next()?.to_lowercase();
                            match k.as_str() {
                                "}" => break,
                                "c" => c = t.v()?,
                                "r" => r = t.f()?,
                                other => return Err(format!("sphere: '{}' inesperado", other)),
                            }
                        }
                        Some(Geom::Sphere(c, r))
                    }
                    other => {
                        warn(format!("geometria '{}' ignorada", other), &mut warnings);
                        let mut depth = 1;
                        while depth > 0 {
                            let k = t.next()?;
                            if k == "{" {
                                depth += 1;
                            } else if k == "}" {
                                depth -= 1;
                            }
                        }
                        None
                    }
                };
                if let Some(g) = geom {
                    let gname = name.unwrap_or_else(|| format!("@anon{}", geoms.len()));
                    if !noinstance {
                        let mat = shader_name
                            .as_deref()
                            .map(|s| lookup_shader(s, &shaders))
                            .unwrap_or(0);
                        let m = transform.unwrap_or(M4::IDENTITY);
                        if let Some(shape) = make_shape(&g, &m) {
                            sc.prims.push(Prim { shape, mat });
                        }
                    }
                    geoms.insert(gname, g);
                }
            }
            "instance" => {
                t.expect("{")?;
                let mut geometry: Option<String> = None;
                let mut transform = M4::IDENTITY;
                let mut shader_name: Option<String> = None;
                loop {
                    let k = t.next()?.to_lowercase();
                    match k.as_str() {
                        "}" => break,
                        "name" => {
                            t.next_word()?;
                        }
                        "geometry" => geometry = Some(t.next_word()?),
                        "transform" => transform = t.matrix()?,
                        "shader" => shader_name = Some(t.next_word()?),
                        "shaders" => {
                            let n = t.i()?;
                            for j in 0..n {
                                let s = t.next_word()?;
                                if j == 0 {
                                    shader_name = Some(s);
                                }
                            }
                        }
                        "modifier" => {
                            t.next_word()?;
                        }
                        "modifiers" => {
                            let n = t.i()?;
                            for _ in 0..n {
                                t.next_word()?;
                            }
                        }
                        other => return Err(format!("instance: '{}' inesperado", other)),
                    }
                }
                let gname = geometry.ok_or("instance sem geometry")?;
                let Some(g) = geoms.get(&gname) else {
                    warn(format!("instance de geometria desconhecida '{}'", gname), &mut warnings);
                    continue;
                };
                let mat = shader_name
                    .as_deref()
                    .map(|s| lookup_shader(s, &shaders))
                    .unwrap_or(0);
                if let Some(shape) = make_shape(g, &transform) {
                    sc.prims.push(Prim { shape, mat });
                }
            }
            other => return Err(format!("bloco desconhecido no .sc: '{}'", other)),
        }
    }

    if have_camera {
        if let (Some(eye), Some(target), Some(up)) = (camera_parts.0, camera_parts.1, camera_parts.2) {
            sc.camera = Some(Camera {
                eye,
                target,
                up,
                fov: camera_parts.3,
                aspect: camera_parts.4,
            });
        }
    }
    if let (Some(r), f) = lens {
        if r > 0.0 {
            sc.lens = Some(crate::scene::Lens { radius: r, focus: f });
        }
    }
    Ok(ScOutput { scene: sc, warnings })
}

fn make_shape(g: &Geom, m: &M4) -> Option<Shape> {
    match g {
        Geom::Cube => Some(Shape::Box { m: *m }),
        Geom::Mesh(i) => Some(Shape::Mesh { m: *m, mesh: *i }),
        Geom::Sphere(c, r) => {
            // Esfera transformada: suporta translação e escala uniforme.
            let center = m.point(*c);
            let s = m.col(0).len();
            Some(Shape::Sphere { c: center, r: r * s })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shiny_diffuse_reads_scalar_reflectivity() {
        let scene = parse("shader { name glaze type shiny diff 0.2 0.4 0.6 refl 0.35 }").unwrap();
        assert!(scene.warnings.is_empty());
        assert!(matches!(scene.scene.materials[1], Material::Shiny { color, refl }
            if color == v3(0.2, 0.4, 0.6) && refl == 0.35));
        for invalid in ["1.1", "-0.1", "NaN"] {
            assert!(parse(&format!("shader {{ name glaze type shiny diff 1 1 1 refl {invalid} }}")).is_err());
        }
    }
}
