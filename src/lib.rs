#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
#[cfg(target_arch = "wasm32")]
mod web;
mod build;
mod cub;
mod es;
mod kite;
mod math;
mod mt;
mod render;
mod sc;
mod scene;
#[cfg(not(target_arch = "wasm32"))]
mod preview;

use math::{v3, V3};
use render::{Accel, RenderOpts, Texture};
use scene::{srgb_to_linear, Camera, Lens, Light, Material, Scene};
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

const HELP: &str = "\
Sunflow Light: renderiza cenas do Structure Synth e do Sunflow

USO
  sunflow-light render <cena.sc | cena.es | cena.cub> [opções]   renderiza uma cena
  sunflow-light kite [opções]                         gera e renderiza um \"binary kite\"
  sunflow-light compare <a.png> <b.png> [--diff d.png] compara duas imagens
  sunflow-light es-vs-sc <cena.es> <cena.sc> [--seed N] confere a geometria gerada com a exportada

OPÇÕES DE RENDER
  -o <arquivo.png>      saída (padrão: renders/<nome>.png)
  --size LxA            resolução (padrão: a do .sc; 1920x1080 para .es e kite)
  --aa N                grade NxN de amostras por pixel (padrão 4 = 16 amostras)
  --ao X                multiplica os raios de oclusão de cada shader (padrão 1)
  --quick               prévia rápida (--aa 2 --ao 0.5)
  --preview3d           exporta instâncias compactadas para o visualizador (requer -o arquivo.cub)
  --grain N             grão monocromático nos meios-tons (0 a 1, padrão 0)
  --fog DENSIDADE COR   névoa por profundidade, ex.: --fog .02 '#cccccc'
  --es-srgb             interpreta cores de caixas .es como sRGB, como na galeria
  --studio              luz da câmera e ambiente da prévia 3D, com oclusão local
  --linear              grava sem a curva sRGB (o padrão é sRGB, como os PNGs do Sunflow)
  --texture concrete    grão fino nas peças escuras e mais sutil nas claras
  --texture charcoal    concreto carvão nas superfícies pretas e cinza-escuras
  --texture I F         ruído no material difuso (intensidade 0..1, frequência por unidade)
  --bg #rrggbb          cor de fundo
  --bg-bottom #rrggbb   degradê vertical de --bg até esta cor
  --interval-floor on|off piso claro do editor do Intervalo em arquivos .es
  --floor sandstone[:Z] piso padrão de arenito fosco, em Z=0 se omitido (também: --floor default)
  --floor matte[:Z]     piso fosco claro
  --floor-size X Y      largura e profundidade do arenito ou piso fosco
  --floor-color #rrggbb cor do arenito (padrão #575451)
  --floor Z             piso horizontal com reflexo suave no modo de oclusão de ambiente
  --sky K               céu com gradiente: o horizonte escurece K (0..1)

LUZ, MATERIAIS E LENTE
  --sun AZ EL           sol e céu com luz rebatida em vez da oclusão de ambiente; AZ 0 = sol atrás
                        da câmera, 90 = à direita, 180 = contraluz; EL = altura em graus
  --point X Y Z P R     luz local branca com --sun; potência P e raio R em unidades da cena
  --fill AZ EL P D      fonte branca adicional com --sun; potência P, diâmetro D em graus
  --fill-color #rrggbb  cor da segunda fonte (padrão branco)
  --unshadowed AZ EL P COR  preenchimento sem sombra na superfície visível (pode repetir)
  --ambient P COR       céu uniforme com intensidade P em unidades lineares
  --bounce-gain X       ganho por rebatida difusa (0 a 1, padrão 1)
  --sun-size GRAUS      diâmetro do sol (padrão 3; menor = sombra mais dura)
  --sun-power X         força do sol (padrão 3)      --sun-color #rrggbb
  --zenith #rrggbb --horizon #rrggbb --ground #rrggbb   cores do céu
  --bounces N           rebatidas da luz (padrão 2)  --light-samples N  raios de luz por ponto (16)
  --neutral-tones       resposta linear nos meios-tons com compressão das altas luzes
  --exposure X          exposição (padrão 0.6)
  --material #rrggbb=glass[:índice]   objetos dessa cor viram vidro (índice padrão 1.5)
  --material #rrggbb=diffuse   acabamento fosco com cor sRGB
  --material #rrggbb=grit[:frequência]  pedra fosca granulada (padrão 5)
  --material #rrggbb=mirror           objetos dessa cor viram espelho (pode repetir --material)
  --material #rrggbb=shiny[:reflexão]  base difusa e reflexo (0 a 1, padrão 0.5)
  --dof P               profundidade de campo: abertura = P% da distância de foco
  --aperture R          o mesmo, com o raio da lente em unidades da cena
  --focus D|auto        distância de foco (auto: o que estiver no centro da imagem)

CÂMERA (.es e kite)
  --camera-from x.sc    usa a câmera de um .sc exportado
  --view ss|auto        ss: câmera padrão/\"set\" do Structure Synth; auto: enquadra (padrão
                        para .es sem câmera)
  --az A --el E         azimute e elevação em graus (modo auto)
  --zoom Z              aproxima (>1) ou afasta (<1)
  --target-shift X Y Z  desloca o ponto de mira (modo auto)
  --fov F               campo de visão horizontal
  --eye X Y Z --look X Y Z --up X Y Z   posiciona a câmera à mão (vale também para .sc)

ESTRUTURA (.es)
  --seed N              semente do Structure Synth (padrão 1, como a caixa Seed)
  --max-objects N       muda o limite de objetos
  --no-grid             não desenha 'grid' (o template do Sunflow não desenhava)

KITE
  --grid N --length N --seed N --twist GRAUS --end-scale S --ramp PASSOS
  --white FRAÇÃO --cube TAM --freq-along F --freq-across F
";

struct Args {
    pos: Vec<String>,
    flags: Vec<(String, Vec<String>)>,
}

impl Args {
    fn parse(raw: Vec<String>) -> Args {
        let takes: &[(&str, usize)] = &[
            ("--fog", 2), ("--cub-floor-index", 1), ("--texture", 2), ("--bg-bottom", 1), ("--interval-floor", 1),
            ("--grain", 1), ("--floor", 1), ("--floor-size", 2), ("--floor-color", 1), ("-o", 1), ("--size", 1), ("--aa", 1), ("--ao", 1), ("--bg", 1), ("--sky", 1),
            ("--camera-from", 1), ("--view", 1), ("--az", 1), ("--el", 1), ("--zoom", 1),
            ("--target-shift", 3), ("--fov", 1), ("--seed", 1), ("--max-objects", 1), ("--grid", 1),
            ("--length", 1), ("--twist", 1), ("--end-scale", 1), ("--ramp", 1), ("--white", 1),
            ("--cube", 1), ("--freq-along", 1), ("--freq-across", 1), ("--diff", 1), ("--pixel-offset", 2),
            ("--eye", 3), ("--look", 3), ("--up", 3),
            ("--aperture", 1), ("--focus", 1), ("--sun", 2), ("--fill", 4), ("--point", 5), ("--sun-size", 1), ("--sun-power", 1),
            ("--fill-color", 1), ("--unshadowed", 4), ("--ambient", 2), ("--bounce-gain", 1), ("--sun-color", 1), ("--zenith", 1), ("--horizon", 1), ("--ground", 1), ("--bounces", 1),
            ("--exposure", 1), ("--light-samples", 1), ("--material", 1), ("--dof", 1),
        ];
        let mut pos = Vec::new();
        let mut flags = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let a = &raw[i];
            if a.starts_with('-') && a.len() > 1 && a.parse::<f64>().is_err() {
                let n = if a == "--texture" && matches!(raw.get(i + 1).map(String::as_str), Some("charcoal" | "concrete")) {
                    1
                } else {
                    takes.iter().find(|(k, _)| k == a).map(|(_, n)| *n).unwrap_or(0)
                };
                let vals = raw[i + 1..(i + 1 + n).min(raw.len())].to_vec();
                flags.push((a.clone(), vals));
                i += 1 + n;
            } else {
                pos.push(a.clone());
                i += 1;
            }
        }
        Args { pos, flags }
    }
    fn has(&self, k: &str) -> bool {
        self.flags.iter().any(|(f, _)| f == k)
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.flags.iter().rev().find(|(f, _)| f == k).and_then(|(_, v)| v.first()).map(|s| s.as_str())
    }
    fn f(&self, k: &str) -> Result<Option<f64>, String> {
        self.get(k)
            .map(|s| s.parse::<f64>().map_err(|_| format!("{} espera número: {}", k, s)))
            .transpose()
    }
    fn all(&self, k: &str) -> Vec<&str> {
        self.flags.iter().filter(|(f, _)| f == k).filter_map(|(_, v)| v.first()).map(|s| s.as_str()).collect()
    }
    fn vals(&self, k: &str) -> Option<&Vec<String>> {
        self.flags.iter().rev().find(|(f, _)| f == k).map(|(_, v)| v)
    }
}

fn parse_hex(s: &str) -> Result<V3, String> {
    let h = s.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map(|v| v as f64 / 255.0);
    if h.len() != 6 {
        return Err(format!("cor inválida: {}", s));
    }
    Ok(v3(
        p(0).map_err(|e| e.to_string())?,
        p(2).map_err(|e| e.to_string())?,
        p(4).map_err(|e| e.to_string())?,
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(not(target_arch = "wasm32"))]
fn default_out(name: &str) -> PathBuf {
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or("saida".into());
    PathBuf::from("renders").join(format!("{}.png", stem))
}

fn size_arg(a: &Args, default: (u32, u32)) -> Result<(u32, u32), String> {
    match a.get("--size") {
        None => Ok(default),
        Some(s) => {
            let (w, h) = s.split_once(['x', 'X']).ok_or(format!("--size espera LxA: {}", s))?;
            Ok((w.parse().map_err(|_| "largura inválida")?, h.parse().map_err(|_| "altura inválida")?))
        }
    }
}

fn camera_for_generated(a: &Args, scene: &Scene, view: &es::ViewSettings, w: u32, h: u32, has_ss_view: bool) -> Result<Camera, String> {
    let aspect = w as f64 / h as f64;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = a.get("--camera-from") {
        let out = sc::parse(&read_text(Path::new(p))?)?;
        let mut c = out.scene.camera.ok_or(format!("{} não tem câmera", p))?;
        // mantém o fov horizontal; o aspecto acompanha a saída se --size foi dado
        if a.has("--size") {
            c.aspect = aspect;
        }
        return Ok(c);
    }
    let mode = a.get("--view").unwrap_or(if has_ss_view { "ss" } else { "auto" });
    let mut cam = if mode == "ss" {
        build::ss_camera(view, aspect)
    } else {
        let av = build::AutoView {
            azimuth: a.f("--az")?.unwrap_or(-35.0),
            elevation: a.f("--el")?.unwrap_or(28.0),
            zoom: a.f("--zoom")?.unwrap_or(1.0),
            up: v3_arg(a, "--up")?,
        };
        let mut c = build::auto_camera(scene, aspect, &av);
        if let Some(v) = a.vals("--target-shift") {
            let n: Vec<f64> = v.iter().filter_map(|s| s.parse().ok()).collect();
            if n.len() == 3 {
                let d = v3(n[0], n[1], n[2]);
                c.eye = c.eye + d;
                c.target = c.target + d;
            }
        }
        c
    };
    if let Some(f) = a.f("--fov")? {
        cam.fov = f;
    }
    apply_camera_overrides(a, &mut cam)?;
    Ok(cam)
}

fn v3_arg(a: &Args, k: &str) -> Result<Option<V3>, String> {
    match a.vals(k) {
        None => Ok(None),
        Some(v) => {
            let n: Vec<f64> = v.iter().map(|s| s.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| format!("{} espera 3 números", k))?;
            if n.len() != 3 {
                return Err(format!("{} espera 3 números", k));
            }
            Ok(Some(v3(n[0], n[1], n[2])))
        }
    }
}

/// --eye / --look / --up substituem partes da câmera.
fn apply_camera_overrides(a: &Args, cam: &mut Camera) -> Result<(), String> {
    if let Some(e) = v3_arg(a, "--eye")? {
        cam.eye = e;
    }
    if let Some(t) = v3_arg(a, "--look")? {
        cam.target = t;
    }
    if let Some(u) = v3_arg(a, "--up")? {
        cam.up = u;
    }
    Ok(())
}

/// Cor dada em #rrggbb, como aparece na tela, convertida para linear.
fn hex_linear(s: &str) -> Result<V3, String> {
    let c = parse_hex(s)?;
    Ok(v3(srgb_to_linear(c.x), srgb_to_linear(c.y), srgb_to_linear(c.z)))
}

/// --material #rrggbb=glass[:eta] | #rrggbb=mirror: troca o material dos objetos com essa cor.
fn apply_materials(a: &Args, scene: &mut Scene) -> Result<(), String> {
    for spec in a.all("--material") {
        let (hex, kind) = spec.split_once('=').ok_or_else(|| format!("--material espera #rrggbb=tipo: {}", spec))?;
        let c = parse_hex(hex)?;
        let want = [(c.x * 255.0).round() as u8, (c.y * 255.0).round() as u8, (c.z * 255.0).round() as u8];
        let tint = hex_linear(hex)?;
        let mut parts = kind.split(':');
        let mat = match parts.next().unwrap_or("") {
            "glass" | "vidro" => Material::Glass {
                color: tint,
                eta: parts.next().map(|e| e.parse::<f64>()).transpose().map_err(|_| format!("índice inválido: {}", spec))?.unwrap_or(1.5),
            },
            "diffuse" if parts.next().is_none() => Material::Diffuse { color: tint },
            "grit" => {
                let frequency = parts.next().unwrap_or("5").parse::<f64>()
                    .map_err(|_| format!("frequência inválida: {}", spec))?;
                if parts.next().is_some() || !frequency.is_finite() || frequency <= 0.0 {
                    return Err("grit requer frequência positiva".into());
                }
                Material::Grit { color: tint, frequency }
            }
            "shiny" => {
                let refl = parts.next().unwrap_or("0.5").parse::<f64>()
                    .map_err(|_| format!("reflexão inválida: {}", spec))?;
                if parts.next().is_some() {
                    return Err(format!("esperado shiny[:reflexão]: {}", spec));
                }
                Material::shiny(tint, refl)?
            }
            "mirror" | "espelho" => Material::Mirror { color: tint },
            other => return Err(format!("material desconhecido '{}' (use glass, mirror, diffuse, grit ou shiny)", other)),
        };
        let mut n = 0;
        for m in scene.materials.iter_mut() {
            // o Structure Synth guarda a cor em HSV inteiro: #a8d4ff pode voltar como #a8d5ff
            if m.hex().is_some_and(|h| (0..3).all(|i| (h[i] as i32 - want[i] as i32).abs() <= 2)) {
                *m = mat;
                n += 1;
            }
        }
        if n == 0 {
            let mut count = vec![0usize; scene.materials.len()];
            for p in &scene.prims {
                count[p.mat] += 1;
            }
            let mut cores: Vec<(usize, String)> = Vec::new();
            for (i, m) in scene.materials.iter().enumerate() {
                if let Some(c) = m.hex() {
                    cores.push((count[i], format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])));
                }
            }
            cores.sort_by(|x, y| y.0.cmp(&x.0));
            let lista: Vec<String> = cores.iter().take(10).map(|(k, c)| format!("{} ({})", c, k)).collect();
            eprintln!("  aviso: nenhum objeto com a cor {} (--material); cores mais usadas: {}", hex, lista.join(", "));
        }
    }
    Ok(())
}

/// --sun AZ EL: sol e céu com luz rebatida. AZ 0 = sol atrás da câmera, 90 = à direita, 180 = contraluz.
fn apply_light(a: &Args, scene: &mut Scene, cam: &Camera) -> Result<(), String> {
    if a.has("--fill-color") && !a.has("--fill") { return Err("--fill-color requer --fill".into()); }
    let Some(v) = a.vals("--sun") else {
        for flag in ["--unshadowed", "--ambient", "--bounce-gain", "--neutral-tones"] {
            if a.has(flag) { return Err(format!("{flag} requer --sun")); }
        }
        if a.has("--point") { return Err("--point requer --sun".into()); }
        if a.vals("--fill").is_some() {
            return Err("--fill requer --sun".into());
        }
        return Ok(());
    };
    let n: Vec<f64> = v.iter().map(|s| s.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| "--sun espera AZ EL".to_string())?;
    if n.len() != 2 {
        return Err("--sun espera AZ EL".into());
    }
    let up = scene.light.as_ref().map(|l| l.up).unwrap_or(cam.up).norm();
    let fwd = cam.target - cam.eye;
    let mut fwd = (fwd - up * fwd.dot(up)).norm();
    if !fwd.x.is_finite() {
        fwd = crate::math::v3(1.0, 0.0, 0.0);
    }
    let right = fwd.cross(up).norm();
    let direction = |az: f64, el: f64| {
        let (az, el) = (az.to_radians(), el.to_radians());
        let horiz = -fwd * az.cos() + right * az.sin();
        (horiz * el.cos() + up * el.sin()).norm()
    };
    let mut l = Light::sunsky(up, direction(n[0], n[1]));
    if let Some(values) = a.vals("--fill") {
        let usage = "--fill espera AZ EL POTÊNCIA DIÂMETRO";
        let params = values.iter().map(|v| v.parse::<f64>()).collect::<Result<Vec<_>, _>>().map_err(|_| usage)?;
        let [az, el, power, diameter] = params[..] else { return Err(usage.into()) };
        if !params.iter().all(|x| x.is_finite()) || power < 0.0 || !(0.0..=180.0).contains(&diameter) {
            return Err("--fill requer valores finitos, potência não negativa e diâmetro de 0 a 180 graus".into());
        }
        l.fill = Some(scene::FillLight {
            color: hex_linear(a.get("--fill-color").unwrap_or("#ffffff"))?,
            dir: direction(az, el), power, cos_radius: (diameter.to_radians() * 0.5).cos(),
        });
    }
    l.neutral_tones = a.has("--neutral-tones");
    for (_, values) in a.flags.iter().filter(|(key, _)| key == "--unshadowed") {
        let usage = "--unshadowed espera AZ EL POTÊNCIA COR";
        let [az, el, power, color] = values.as_slice() else { return Err(usage.into()); };
        let number = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(usage);
        let power = number(power)?;
        if power < 0.0 { return Err(usage.into()); }
        l.unshadowed.push((direction(number(az)?, number(el)?), hex_linear(color)? * power));
    }
    if let Some(values) = a.vals("--ambient") {
        if ["--zenith", "--horizon", "--ground"].iter().any(|flag| a.has(flag)) {
            return Err("--ambient substitui --zenith, --horizon e --ground".into());
        }
        let usage = "--ambient espera intensidade não negativa e cor";
        let [power, color] = values.as_slice() else { return Err(usage.into()); };
        let p = power.parse::<f64>().ok().filter(|p| p.is_finite() && *p >= 0.).ok_or(usage)?;
        l.zenith = hex_linear(color)? * p;
        l.horizon = l.zenith;
        l.ground = l.zenith;
    }
    if a.has("--bounce-gain") {
        l.bounce_gain = a.f("--bounce-gain")?.filter(|p| (0.0..=1.0).contains(p))
            .ok_or("--bounce-gain espera um valor entre 0 e 1")?;
    }
    if let Some(values) = a.vals("--point") {
        let usage = "--point espera X Y Z POTÊNCIA RAIO";
        let params = values.iter().map(|v| v.parse::<f64>()).collect::<Result<Vec<_>, _>>().map_err(|_| usage)?;
        let [x, y, z, power, radius] = params[..] else { return Err(usage.into()) };
        if !params.iter().all(|v| v.is_finite()) || power < 0.0 || radius < 0.0 {
            return Err("--point requer valores finitos, potência e raio não negativos".into());
        }
        l.point = Some(scene::PointLight { position: v3(x, y, z), power, radius });
    }
    if let Some(sz) = a.f("--sun-size")? {
        l.sun_cos = (sz.to_radians() * 0.5).cos();
    }
    let power = a.f("--sun-power")?.unwrap_or(3.0);
    l.sun = match a.get("--sun-color") {
        Some(h) => hex_linear(h)?,
        None => scene::hex("#fff0d8"),
    } * power;
    if let Some(h) = a.get("--zenith") {
        l.zenith = hex_linear(h)?;
    }
    if let Some(h) = a.get("--horizon") {
        l.horizon = hex_linear(h)?;
    }
    if let Some(h) = a.get("--ground") {
        l.ground = hex_linear(h)?;
    }
    if let Some(b) = a.f("--bounces")? {
        l.bounces = b as u32;
    }
    if let Some(k) = a.f("--light-samples")? {
        l.samples = k as u32;
    }
    if let Some(e) = a.f("--exposure")? {
        l.exposure = e;
    }
    scene.light = Some(l);
    Ok(())
}

const CHARCOAL: [u8; 3] = [60; 3];

fn apply_charcoal(scene: &mut Scene) {
    let gray = CHARCOAL[0] as f64 / 255.0;
    let linear = srgb_to_linear(gray);
    for mat in &mut scene.materials {
        let Some([r, g, b]) = mat.hex() else { continue };
        if r != g || g != b || r > 64 { continue; }
        match mat {
            Material::AmbOcc { bright, .. } => *bright = v3(gray, gray, gray),
            Material::Diffuse { color } | Material::Shiny { color, .. } => *color = v3(linear, linear, linear),
            _ => {}
        }
    }
}

fn parse_texture(a: &Args) -> Result<Texture, String> {
    Ok(match a.vals("--texture").map(Vec::as_slice) {
        Some([name]) if name == "charcoal" => Texture::Charcoal(CHARCOAL),
        Some([name]) if name == "concrete" => Texture::Concrete,
        None => Texture::Plain,
        Some(v) => {
            let err = "--texture requer intensidade de 0 a 1 e frequência positiva";
            let [amount, freq] = v else { return Err(err.into()) };
            let amount = amount.parse::<f64>().map_err(|_| err)?;
            let freq = freq.parse::<f64>().map_err(|_| err)?;
            if !(0.0..=1.0).contains(&amount) || !freq.is_finite() || freq <= 0.0 {
                return Err(err.into());
            }
            if amount > 0.0 { Texture::Noise(amount, freq) } else { Texture::Plain }
        }
    })
}

// A plataforma é adicionada após o enquadramento para não afastar a câmera.
fn add_studio_floor(a: &Args, scene: &mut Scene, eye_z: f64) -> Result<bool, String> {
    let spec = a.get("--floor").unwrap_or("");
    let (name, height) = spec.split_once(':').unwrap_or((spec, "0"));
    if !matches!(name, "sandstone" | "default" | "matte") {
        if a.has("--floor-size") { return Err("--floor-size requer piso de arenito ou fosco".into()); }
        if a.has("--floor-color") { return Err("--floor-color requer --floor sandstone ou default".into()); }
        return Ok(false);
    }
    let z = height.parse::<f64>().map_err(|_| "altura inválida para o piso")?;
    if !z.is_finite() || z >= eye_z {
        return Err("o piso precisa ficar abaixo da câmera".into());
    }
    let mat = scene.materials.len();
    let (width, depth) = if let Some(values) = a.vals("--floor-size") {
        let usage = "--floor-size espera largura e profundidade positivas";
        let [x, y] = values.as_slice() else { return Err(usage.into()); };
        let dimension = |s: &str| s.parse::<f64>().ok()
            .filter(|v| v.is_finite() && *v > 0.).ok_or(usage);
        (dimension(x)?, dimension(y)?)
    } else { (360., 238.) };
    let matte = name == "matte";
    let color = hex_linear(a.get("--floor-color").unwrap_or(if matte { "#cecece" } else { "#575451" }))?;
    scene.materials.push(if matte { Material::Diffuse { color } } else { Material::Grit { color, frequency: 14.0 } });
    let m = math::M4::translation(-width/2., -depth/2., z - 1.).mul(&math::M4::scale(width, depth, 1.));
    scene.prims.push(scene::Prim { shape: scene::Shape::Box { m }, mat });
    Ok(true)
}

fn prepare(a: &Args, scene: &mut Scene, cam: &Camera, w: u32, h: u32) -> Result<Option<(RenderOpts, f64)>, String> {
    if let Some(bg) = a.get("--bg") {
        scene.background = hex_linear(bg)?;
    }
    apply_materials(a, scene)?;
    let studio_floor = add_studio_floor(a, scene, cam.eye.z)?;
    let texture = parse_texture(a)?;
    // In gallery scripts pure black can be a grid outline next to dark concrete.
    if matches!(texture, Texture::Charcoal(_)) || (matches!(texture, Texture::Concrete) && !a.has("--es-srgb")) {
        apply_charcoal(scene);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if a.has("--preview3d") {
        let path = a.get("-o").ok_or("--preview3d requer -o arquivo.cub")?;
        preview::write(scene, cam, Path::new(path)).map_err(|e| e.to_string())?;
        return Ok(None);
    }
    apply_light(a, scene, cam)?;
    let studio = a.has("--studio");
    if studio && scene.light.is_some() {
        return Err("--studio não combina com iluminação solar".into());
    }
    if studio || a.has("--es-srgb") {
        // CUB1 stores display RGB. Match the preview's linear diffuse colors.
        for mat in &mut scene.materials {
            if let Material::AmbOcc { bright: c, .. } = *mat {
                *mat = Material::Diffuse {
                    color: v3(srgb_to_linear(c.x), srgb_to_linear(c.y), srgb_to_linear(c.z)),
                };
            }
        }
    }
    let focus = match a.get("--focus") {
        None | Some("auto") => None,
        Some(f) => Some(f.parse::<f64>().map_err(|_| format!("--focus espera distância ou auto: {}", f))?),
    };
    // --aperture R: raio da lente em unidades da cena; --dof P: raio = P% da distância de foco
    let radius = match (a.f("--aperture")?, a.f("--dof")?) {
        (Some(r), _) => Some(r),
        (None, Some(pct)) => {
            let f = match focus {
                Some(f) => f,
                None => {
                    let (accel, _) = Accel::build(scene);
                    render::auto_focus(cam, &accel).unwrap_or((cam.target - cam.eye).len())
                }
            };
            Some(f * pct / 100.0)
        }
        _ => None,
    };
    if let Some(r) = radius {
        scene.lens = if r > 0.0 { Some(Lens { radius: r, focus }) } else { None };
    } else if let (Some(l), Some(f)) = (scene.lens.as_mut(), focus) {
        l.focus = Some(f);
    }
    if let Some(k) = a.f("--sky")? {
        scene.sky = Some((cam.up.norm(), k.clamp(0.0, 1.0)));
    }
    let quick = a.has("--quick");
    let grain = if a.has("--grain") {
        a.f("--grain")?.filter(|v| (0.0..=1.0).contains(v))
            .ok_or("--grain requer intensidade de 0 a 1")?
    } else { 0.0 };
    let floor = if studio_floor { None } else { a.f("--floor")? };
    if !studio_floor && a.has("--floor") && !floor.is_some_and(|z| z.is_finite() && z < cam.eye.z && scene.light.is_none()) {
        return Err("--floor requer Z finito abaixo da câmera, sem iluminação solar".into());
    }
    let bg_bottom = if a.has("--bg-bottom") {
        if a.get("--bg").is_none() { return Err("--bg-bottom requer --bg".into()) }
        Some(hex_linear(a.get("--bg-bottom").ok_or("faltou a cor de --bg-bottom")?)?)
    } else { None };
    let fog = if let Some(values) = a.vals("--fog") {
        let usage = "--fog espera densidade não negativa e cor #rrggbb";
        let [amount, color] = values.as_slice() else { return Err(usage.into()) };
        let density = amount.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.).ok_or(usage)?;
        let tint = parse_hex(color)?;
        (density > 0.).then_some((density, tint))
    } else { None };
    let opts = RenderOpts {
        fog,
        texture,
        bg_bottom,
        floor,
        aa_side: a.f("--aa")?.map(|v| v as u32).unwrap_or(if quick { 2 } else { 4 }),
        ao_mul: a.f("--ao")?.unwrap_or(if quick { 0.5 } else { 1.0 }),
        srgb_output: !a.has("--linear"),
        width: w,
        height: h,
        pixel_offset: match a.vals("--pixel-offset") {
            Some(v) if v.len() == 2 => (v[0].parse().unwrap_or(0.0), v[1].parse().unwrap_or(0.0)),
            _ => (0.0, 0.0),
        },
        studio,
        light_bg: a.has("--bg"),
    };
    Ok(Some((opts, grain)))
}

#[cfg(not(target_arch = "wasm32"))]
fn do_render(a: &Args, mut scene: Scene, cam: Camera, w: u32, h: u32, out: &Path, label: &str) -> Result<(), String> {
    let Some((opts, grain)) = prepare(a, &mut scene, &cam, w, h)? else { return Ok(()) };
    let t0 = Instant::now();
    let (accel, skipped) = Accel::build(&scene);
    if skipped > 0 {
        eprintln!("  aviso: {} objetos degenerados ignorados", skipped);
    }
    eprintln!(
        "{}: {} objetos, {}x{}, {} amostras/pixel, BVH em {:.1}s",
        label,
        scene.prims.len(),
        w,
        h,
        opts.aa_side * opts.aa_side,
        t0.elapsed().as_secs_f64()
    );
    let t1 = Instant::now();
    let mut img = render::render(&scene, &cam, &accel, &opts, true);
    if grain > 0.0 {
        img.film_grain(grain);
    }
    if let Some(dir) = out.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }
    render::write_png(&img, out)?;
    eprintln!("  -> {} ({:.1}s)", out.display(), t1.elapsed().as_secs_f64());
    Ok(())
}

// The editor exports a standalone .es, but users can also paste just the sculpture.
// Only replace the exact footer produced by the Interval editor.
fn render_script(a: &Args, src: &str, seed: u32, limit: Option<i64>) -> Result<es::BuildResult, String> {
    const FLOOR: &str = "{ z -6.75 s 240 240 1 color #cecece } box";
    if !a.has("--interval-floor") {
        return es::build(src, seed, limit);
    }
    let body = src.trim_end().strip_suffix(FLOOR)
        .filter(|prefix| prefix.ends_with('\n')).unwrap_or(src);
    match a.get("--interval-floor") {
        Some("on") => es::build(&format!("{body}\n{FLOOR}\n"), seed, limit),
        Some("off") => es::build(body, seed, limit),
        _ => Err("--interval-floor espera on ou off".into()),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn cmd_render(a: &Args) -> Result<(), String> {
    let input = a.pos.get(1).ok_or("faltou o arquivo da cena")?;
    let path = Path::new(input);
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let out = a.get("-o").map(PathBuf::from).unwrap_or_else(|| default_out(input));
    if ext == "cub" {
        let (w,h) = size_arg(a, (1920,1080))?;
        let (scene,cam) = cub::load(&cub::read(path)?, a, w, h)?;
        return do_render(a, scene, cam, w, h, &out, input);
    }
    let src = read_text(path)?;
    if ext == "sc" {
        let parsed = sc::parse(&src)?;
        for w in &parsed.warnings {
            eprintln!("  aviso: {}", w);
        }
        let scene = parsed.scene;
        let (w, h) = size_arg(a, (scene.width, scene.height))?;
        let mut cam = scene.camera.clone().ok_or("o .sc não tem câmera")?;
        if let Some(f) = a.f("--fov")? {
            cam.fov = f;
        }
        apply_camera_overrides(a, &mut cam)?;
        do_render(a, scene, cam, w, h, &out, input)
    } else {
        let seed = a.f("--seed")?.map(|v| v as u32).unwrap_or(1);
        let t0 = Instant::now();
        let built = render_script(a, &src, seed, a.f("--max-objects")?.map(|v| v as i64))?;
        let mut warnings = built.warnings.clone();
        let conv = build::ConvertOpts {
            grids: !a.has("--no-grid"),
            grid_width: 0.05,
            ao_samples: 16,
            ao_dist: 6.0,
        };
        let mut scene = build::objects_to_scene(&built.objects, &conv, &mut warnings);
        for w in &warnings {
            eprintln!("  aviso: {}", w);
        }
        eprintln!(
            "  estrutura: {} objetos em {} gerações ({:.2}s, semente {})",
            built.objects.len(),
            built.generations,
            t0.elapsed().as_secs_f64(),
            seed
        );
        if let Some(bg) = built.view.background {
            scene.background = bg;
        }
        let (w, h) = size_arg(a, (1920, 1080))?;
        let v = &built.view;
        let has_ss_view = v.translation.is_some() || v.rotation.is_some() || v.scale.is_some() || v.pivot.is_some();
        let cam = camera_for_generated(a, &scene, &built.view, w, h, has_ss_view)?;
        do_render(a, scene, cam, w, h, &out, input)
    }
}

fn kite_scene(a: &Args) -> Result<(Scene, Camera, kite::KiteParams, u32, u32), String> {
    let mut p = kite::KiteParams::default();
    if let Some(v) = a.f("--grid")? {
        p.grid = v as u32;
    }
    if let Some(v) = a.f("--length")? {
        p.length = v as u32;
    }
    if let Some(v) = a.f("--seed")? {
        p.seed = v as u64;
    }
    if let Some(v) = a.f("--twist")? {
        p.twist = v;
    }
    if let Some(v) = a.f("--end-scale")? {
        p.end_scale = v;
    }
    if let Some(v) = a.f("--ramp")? {
        p.ramp = v;
    }
    if let Some(v) = a.f("--white")? {
        p.white = v;
    }
    if let Some(v) = a.f("--cube")? {
        p.cube = v;
    }
    if let Some(v) = a.f("--freq-along")? {
        p.freq_along = v;
    }
    if let Some(v) = a.f("--freq-across")? {
        p.freq_across = v;
    }
    let objs = kite::generate(&p);
    let mut warnings = Vec::new();
    let conv = build::ConvertOpts {
        grids: true,
        grid_width: 0.05,
        ao_samples: 16,
        ao_dist: 6.0,
    };
    let mut scene = build::objects_to_scene(&objs, &conv, &mut warnings);
    scene.background = v3(0.42, 0.42, 0.42);
    let (w, h) = size_arg(a, (1920, 1080))?;
    let cam = if a.has("--view") || a.has("--camera-from") || a.has("--az") || a.has("--el") {
        camera_for_generated(a, &scene, &es::ViewSettings::default(), w, h, false)?
    } else {
        // close-up: de frente para a lateral do bloco, olhando ao longo dos tentáculos
        let g = p.grid as f64;
        let mut c = Camera {
            eye: v3(-g / 3.0, -0.917 * g, 0.833 * g),
            target: v3(1.25 * g, 0.5 * g, 0.375 * g),
            up: v3(0.0, 0.0, 1.0),
            fov: a.f("--fov")?.unwrap_or(55.0),
            aspect: w as f64 / h as f64,
        };
        apply_camera_overrides(a, &mut c)?;
        c
    };
    Ok((scene, cam, p, w, h))
}

#[cfg(not(target_arch = "wasm32"))]
fn cmd_kite(a: &Args) -> Result<(), String> {
    let (scene, cam, p, w, h) = kite_scene(a)?;
    let out = a
        .get("-o")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("renders/kite-{}x{}-s{}.png", p.grid, p.length, p.seed)));
    eprintln!("  kite: {:?}", p);
    do_render(a, scene, cam, w, h, &out, "kite")
}

#[cfg(not(target_arch = "wasm32"))]
fn cmd_compare(a: &Args) -> Result<(), String> {
    let pa = a.pos.get(1).ok_or("faltou a primeira imagem")?;
    let pb = a.pos.get(2).ok_or("faltou a segunda imagem")?;
    let ia = render::read_png(Path::new(pa))?;
    let ib = render::read_png(Path::new(pb))?;
    if (ia.width, ia.height) != (ib.width, ib.height) {
        return Err(format!(
            "tamanhos diferentes: {}x{} e {}x{}",
            ia.width, ia.height, ib.width, ib.height
        ));
    }
    let n = ia.rgb.len() as f64;
    let mut sum_abs = 0.0;
    let mut sum_sq = 0.0;
    let mut sum_signed = 0.0;
    for (x, y) in ia.rgb.iter().zip(&ib.rgb) {
        let d = *x as f64 - *y as f64;
        sum_abs += d.abs();
        sum_sq += d * d;
        sum_signed += d;
    }
    let mse = sum_sq / n;
    let psnr = if mse > 0.0 { 10.0 * (255.0f64 * 255.0 / mse).log10() } else { f64::INFINITY };
    // erro em versão reduzida 8x (ignora ruído e diferenças de anti-aliasing)
    let f = 8u32;
    let (sw, sh) = (ia.width / f, ia.height / f);
    let mut small_abs = 0.0;
    for y in 0..sh {
        for x in 0..sw {
            for c in 0..3 {
                let mut s = [0.0, 0.0];
                for dy in 0..f {
                    for dx in 0..f {
                        let o = (((y * f + dy) * ia.width + x * f + dx) * 3 + c) as usize;
                        s[0] += ia.rgb[o] as f64;
                        s[1] += ib.rgb[o] as f64;
                    }
                }
                small_abs += ((s[0] - s[1]) / (f * f) as f64).abs();
            }
        }
    }
    println!(
        "erro médio {:.2}/255 | viés (a-b) {:+.2} | PSNR {:.2} dB | erro médio reduzido 8x {:.2}/255",
        sum_abs / n,
        sum_signed / n,
        psnr,
        small_abs / (sw * sh * 3) as f64
    );
    if let Some(d) = a.get("--diff") {
        let rgb: Vec<u8> = ia
            .rgb
            .chunks(3)
            .zip(ib.rgb.chunks(3))
            .flat_map(|(p, q)| {
                let d: f64 = (0..3).map(|i| p[i] as f64 - q[i] as f64).sum::<f64>() / 3.0;
                let v = (d * 4.0).clamp(-255.0, 255.0);
                if v >= 0.0 {
                    [v as u8, 0, 0]
                } else {
                    [0, 0, (-v) as u8]
                }
            })
            .collect();
        render::write_png(
            &render::Image {
                width: ia.width,
                height: ia.height,
                rgb,
            },
            Path::new(d),
        )?;
        println!("diferença (vermelho: a mais clara; azul: b mais clara, x4) -> {}", d);
    }
    Ok(())
}

/// Confere se o interpretador de .es gera as mesmas caixas (matriz e cor) que o .sc exportado.
#[cfg(not(target_arch = "wasm32"))]
fn cmd_es_vs_sc(a: &Args) -> Result<(), String> {
    let pe = a.pos.get(1).ok_or("faltou o .es")?;
    let ps = a.pos.get(2).ok_or("faltou o .sc")?;
    let seed = a.f("--seed")?.map(|v| v as u32).unwrap_or(1);
    let built = es::build(&read_text(Path::new(pe))?, seed, None)?;
    let parsed = sc::parse(&read_text(Path::new(ps))?)?;
    let key = |m: &math::M4, c: V3| -> Vec<i64> {
        let mut k = Vec::with_capacity(15);
        for r in 0..3 {
            for col in 0..4 {
                k.push((m.m[r][col] * 1e3).round() as i64);
            }
        }
        k.extend([(c.x * 1e3).round() as i64, (c.y * 1e3).round() as i64, (c.z * 1e3).round() as i64]);
        k
    };
    let mut from_es: Vec<Vec<i64>> = built
        .objects
        .iter()
        .filter(|o| o.kind == es::PrimKind::Box)
        .map(|o| key(&o.matrix, o.rgb))
        .collect();
    let mut from_sc: Vec<Vec<i64>> = parsed
        .scene
        .prims
        .iter()
        .filter_map(|p| match (&p.shape, parsed.scene.materials[p.mat]) {
            (scene::Shape::Box { m }, scene::Material::AmbOcc { bright, .. }) => {
                if m.m[0][0].abs() < 0.01 && m.m[1][1].abs() < 0.01 && m.m[0][3] == 0.0 {
                    None // o cubo-modelo minúsculo do template
                } else {
                    Some(key(m, bright))
                }
            }
            _ => None,
        })
        .collect();
    from_es.sort();
    from_sc.sort();
    let (mut i, mut j, mut same) = (0, 0, 0);
    let near = |x: &Vec<i64>, y: &Vec<i64>| x.iter().zip(y).all(|(p, q)| (p - q).abs() <= 2);
    while i < from_es.len() && j < from_sc.len() {
        if near(&from_es[i], &from_sc[j]) {
            same += 1;
            i += 1;
            j += 1;
        } else if from_es[i] < from_sc[j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    println!(
        "semente {}: .es gerou {} caixas, .sc tem {}; {} coincidem ({:.1}%)",
        seed,
        from_es.len(),
        from_sc.len(),
        same,
        100.0 * same as f64 / from_sc.len().max(1) as f64
    );
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let a = Args::parse(raw);
    let res = match a.pos.first().map(|s| s.as_str()) {
        Some("render") => cmd_render(&a),
        Some("kite") => cmd_kite(&a),
        Some("compare") => cmd_compare(&a),
        Some("es-vs-sc") => cmd_es_vs_sc(&a),
        _ => {
            print!("{}", HELP);
            Ok(())
        }
    };
    if let Err(e) = res {
        eprintln!("erro: {}", e);
        std::process::exit(1);
    }
}


#[cfg(test)]
mod light_tests {
    use super::*;

    #[test]
    fn fill_is_independent_of_sun() {
        let camera = Camera {
            eye: v3(0., -1., 0.), target: v3(0., 0., 0.), up: v3(0., 0., 1.),
            fov: 60., aspect: 1.,
        };
        let light = |args: &str| {
            let mut scene = Scene::default();
            let args = Args::parse(args.split_whitespace().map(String::from).collect());
            apply_light(&args, &mut scene, &camera).map(|_| scene.light.unwrap())
        };
        let sun = light("--sun 0 30").unwrap();
        let both = light("--sun 0 30 --fill 180 0 1.8 3").unwrap();
        assert!(sun.fill.is_none());
        assert_eq!((sun.sun_dir - both.sun_dir).len(), 0.);
        assert_eq!((sun.sun - both.sun).len(), 0.);
        let fill = both.fill.unwrap();
        assert!((fill.dir - v3(0., 1., 0.)).len() < 1e-10);
        assert_eq!(fill.power, 1.8);
        let rig = light("--sun 0 30 --fill 0 90 1.2 24 --fill-color #0000ff --unshadowed 90 0 1.03 #ff0000 --unshadowed 0 -90 .58 #00ff00 --ambient .69 #ff0000 --bounce-gain .25").unwrap();
        assert_eq!(rig.unshadowed.len(), 2);
        assert!((rig.unshadowed[0].0 - v3(1., 0., 0.)).len() < 1e-10);
        assert!((rig.unshadowed[1].0 - v3(0., 0., -1.)).len() < 1e-10);
        assert_eq!(rig.fill.unwrap().color.z, 1.);
        assert_eq!(rig.unshadowed[0].1.x, 1.03);
        assert_eq!(rig.unshadowed[1].1.y, 0.58);
        assert_eq!(rig.sky(camera.up).y, 0.);
        assert_eq!(rig.sky(camera.up).x, 0.69);
        assert_eq!(rig.sky(-camera.up).x, 0.69);
        assert_eq!(rig.bounce_gain, 0.25);
        for invalid in ["--ambient -1 #ffffff", "--ambient .5 #ffffff --ground #000000", "--unshadowed 1 2",
                        "--unshadowed 1 NaN .2 #ffffff", "--bounce-gain 2"] {
            assert!(light(&format!("--sun 0 30 {invalid}")).is_err());
        }
        assert!(light("--fill 180 0 1 3").is_err());
        assert!(light("--sun 0 30 --fill 180 0 -1 3").is_err());
    }
}

#[cfg(test)]
mod texture_tests {
    use super::*;

    #[test]
    fn sandstone_is_the_default_studio_floor() {
        let add = |value: &str| {
            let args = Args::parse(vec!["--floor".into(), value.into()]);
            let mut scene = Scene::default();
            add_studio_floor(&args, &mut scene, 1.)?;
            Ok::<_, String>(scene)
        };
        for name in ["sandstone", "default"] {
            let scene = add(name).unwrap();
            assert_eq!(scene.materials[0].hex(), Some([87, 84, 81]));
            assert!(matches!(scene.materials[0], Material::Grit { frequency: 14., .. }));
            assert_eq!(scene.prims.len(), 1);
        }
        assert!(add("sandstone:1").is_err());
        assert!(add("sandstone:NaN").is_err());
        assert!(add("-5.95").unwrap().prims.is_empty());
    }

    #[test]
    fn finite_studio_floor_matches_selected_dimensions() {
        let build = |dims: &str| {
            let args = Args::parse(format!("--floor matte:-5.75 --floor-size {dims}").split_whitespace().map(String::from).collect());
            let mut scene = Scene::default();
            add_studio_floor(&args, &mut scene, 1.)?;
            Ok::<_, String>(scene)
        };
        let scene = build("24 12").unwrap();
        let scene::Shape::Box { m } = scene.prims[0].shape else { panic!() };
        assert!((m.point(v3(1., 1., 1.)) - v3(12., 6., -5.75)).len() < 1e-9);
        for dims in ["12", "NaN 2", "0 2", "1 -1"] { assert!(build(dims).is_err()); }
    }

    #[test]
    fn studio_tint_requires_a_stone_floor() {
        let tint = |floor: &str| {
            let args = Args::parse(vec!["--floor".into(), floor.into(), "--floor-color".into(), "#c9c5c1".into()]);
            let mut scene = Scene::default();
            add_studio_floor(&args, &mut scene, 1.)?;
            Ok::<_, String>(scene.materials[0].hex())
        };
        assert_eq!(tint("sandstone:-5.95").unwrap(), Some([201,197,193]));
        assert!(tint("-5.95").is_err());
    }

    #[test]
    fn charcoal_preserves_light_and_colored_materials() {
        let mut scene = Scene::default();
        scene.materials = vec![
            Material::AmbOcc { bright: v3(0.07, 0.07, 0.07), dark: v3(0., 0., 0.), samples: 4, dist: 6. },
            Material::Diffuse { color: v3(0., 0., 0.) },
            Material::Diffuse { color: v3(1., 1., 1.) },
            Material::Diffuse { color: v3(0.03, 0., 0.) },
        ];
        let red = scene.materials[3].hex();
        apply_charcoal(&mut scene);
        let colors: Vec<_> = scene.materials.iter().map(Material::hex).collect();
        assert_eq!(colors, [Some(CHARCOAL), Some(CHARCOAL), Some([255; 3]), red]);
    }

    #[test]
    fn named_and_numeric_textures_leave_the_next_flag_intact() {
        for value in ["charcoal", "concrete", ".4 12"] {
            let flags = format!("--texture {} --aa 3", value);
            let args = Args::parse(flags.split_whitespace().map(String::from).collect());
            assert_eq!(args.get("--aa"), Some("3"));
            assert_eq!(args.vals("--texture").unwrap().join(" "), value);
        }
    }
}
