//! Interpretador de EisenScript (.es), a linguagem do Structure Synth.
//!
//! Tradução fiel do código do Structure Synth (Mikael Hvidtfeldt Christensen, GPL): pré-processador
//! (#define, random[a,b]), tokenizador, parser, regras ambíguas com peso, maxdepth com regra de
//! aposentadoria, laços "N * { ... }", construção em largura (padrão) ou em profundidade
//! ("set recursion depth") e o mesmo gerador aleatório (MT19937), para que a mesma semente produza
//! a mesma estrutura.

use crate::math::{v3, M4, V3};
use crate::mt::Mt;
use std::collections::HashMap;

// ---------------------------------------------------------------- cores (QColor do Qt 4)

/// Converte RGB 0..255 em (hue, sat, val) como QColor::toHsv() + hue()/saturation()/value() do Qt 4:
/// hue inteiro (-1 se cinza), sat e val como inteiros 0..255.
pub fn qt_hsv(r: u8, g: u8, b: u8) -> (i32, i32, i32) {
    let r = (r as u32 * 0x101) as f64 / 65535.0;
    let g = (g as u32 * 0x101) as f64 / 65535.0;
    let b = (b as u32 * 0x101) as f64 / 65535.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let value = (max * 65535.0).round() as i32;
    if delta.abs() < 1e-12 {
        return (-1, 0, value >> 8);
    }
    let sat = (delta / max * 65535.0).round() as i32;
    let mut h = if (r - max).abs() < 1e-12 {
        (g - b) / delta
    } else if (g - max).abs() < 1e-12 {
        2.0 + (b - r) / delta
    } else {
        4.0 + (r - g) / delta
    };
    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }
    let hue100 = (h * 100.0).round() as i32;
    (hue100 / 100, sat >> 8, value >> 8)
}

fn named_color(name: &str) -> Option<(u8, u8, u8)> {
    let n = name.to_lowercase();
    if let Some(hex) = n.strip_prefix('#') {
        let d = |s: &str| u8::from_str_radix(s, 16).ok();
        return match hex.len() {
            3 => {
                let c: Vec<u8> = hex
                    .chars()
                    .map(|c| u8::from_str_radix(&c.to_string(), 16).ok().map(|v| v * 17))
                    .collect::<Option<Vec<u8>>>()?;
                Some((c[0], c[1], c[2]))
            }
            6 => Some((d(&hex[0..2])?, d(&hex[2..4])?, d(&hex[4..6])?)),
            9 => Some((d(&hex[0..2])?, d(&hex[3..5])?, d(&hex[6..8])?)),
            12 => Some((d(&hex[0..2])?, d(&hex[4..6])?, d(&hex[8..10])?)),
            _ => None,
        };
    }
    // Nomes SVG mais comuns (o Qt aceita a lista inteira do SVG).
    let table: &[(&str, (u8, u8, u8))] = &[
        ("white", (255, 255, 255)),
        ("black", (0, 0, 0)),
        ("red", (255, 0, 0)),
        ("green", (0, 128, 0)),
        ("lime", (0, 255, 0)),
        ("blue", (0, 0, 255)),
        ("yellow", (255, 255, 0)),
        ("cyan", (0, 255, 255)),
        ("aqua", (0, 255, 255)),
        ("magenta", (255, 0, 255)),
        ("fuchsia", (255, 0, 255)),
        ("orange", (255, 165, 0)),
        ("purple", (128, 0, 128)),
        ("grey", (128, 128, 128)),
        ("gray", (128, 128, 128)),
        ("lightgrey", (211, 211, 211)),
        ("lightgray", (211, 211, 211)),
        ("darkgrey", (169, 169, 169)),
        ("darkgray", (169, 169, 169)),
        ("silver", (192, 192, 192)),
        ("brown", (165, 42, 42)),
        ("pink", (255, 192, 203)),
        ("gold", (255, 215, 0)),
        ("navy", (0, 0, 128)),
        ("teal", (0, 128, 128)),
        ("olive", (128, 128, 0)),
        ("maroon", (128, 0, 0)),
        ("darkred", (139, 0, 0)),
        ("darkgreen", (0, 100, 0)),
        ("darkblue", (0, 0, 139)),
        ("lightblue", (173, 216, 230)),
        ("skyblue", (135, 206, 235)),
        ("violet", (238, 130, 238)),
        ("indigo", (75, 0, 130)),
        ("beige", (245, 245, 220)),
        ("ivory", (255, 255, 240)),
        ("khaki", (240, 230, 140)),
        ("salmon", (250, 128, 114)),
        ("tomato", (255, 99, 71)),
        ("coral", (255, 127, 80)),
        ("chocolate", (210, 105, 30)),
        ("tan", (210, 180, 140)),
        ("crimson", (220, 20, 60)),
        ("turquoise", (64, 224, 208)),
        ("orchid", (218, 112, 214)),
        ("plum", (221, 160, 221)),
        ("wheat", (245, 222, 179)),
        ("whitesmoke", (245, 245, 245)),
        ("gainsboro", (220, 220, 220)),
        ("dimgray", (105, 105, 105)),
        ("dimgrey", (105, 105, 105)),
        ("slategray", (112, 128, 144)),
        ("steelblue", (70, 130, 180)),
        ("royalblue", (65, 105, 225)),
        ("forestgreen", (34, 139, 34)),
        ("seagreen", (46, 139, 87)),
        ("darkorange", (255, 140, 0)),
        ("orangered", (255, 69, 0)),
        ("goldenrod", (218, 165, 32)),
        ("sienna", (160, 82, 45)),
        ("firebrick", (178, 34, 34)),
        ("hotpink", (255, 105, 180)),
        ("deeppink", (255, 20, 147)),
        ("lavender", (230, 230, 250)),
        ("mintcream", (245, 255, 250)),
        ("snow", (255, 250, 250)),
    ];
    table.iter().find(|(k, _)| *k == n).map(|(_, c)| *c)
}

/// HSV (h em graus, s e v em 0..1) para RGB, igual ao ColorUtils::HSVtoRGB do Structure Synth.
pub fn hsv_to_rgb(hsv: V3) -> V3 {
    let mut h = hsv.x;
    if h >= 360.0 {
        h -= 360.0;
    }
    let hi = ((h / 60.0) as i32) % 6;
    let f = h / 60.0 - hi as f64;
    let (s, v) = (hsv.y, hsv.z);
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match hi {
        0 => v3(v, t, p),
        1 => v3(q, v, p),
        2 => v3(p, v, t),
        3 => v3(p, q, v),
        4 => v3(t, p, v),
        5 => v3(v, p, q),
        _ => v3(0.0, 0.0, 0.0),
    }
}

// ---------------------------------------------------------------- pré-processador

/// Formata como QString::number(double): 6 algarismos significativos, sem zeros à direita.
pub fn qt_number(d: f64) -> String {
    if d == 0.0 {
        return "0".into();
    }
    let exp = d.abs().log10().floor() as i32;
    if !(-5..6).contains(&exp) {
        let s = format!("{:.5e}", d);
        let (mant, e) = s.split_once('e').unwrap();
        let mant = mant.trim_end_matches('0').trim_end_matches('.');
        let e: i32 = e.parse().unwrap();
        return format!("{}e{}{:02}", mant, if e < 0 { '-' } else { '+' }, e.abs());
    }
    let decimals = (5 - exp).max(0) as usize;
    let s = format!("{:.*}", decimals, d);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

pub fn preprocess(input: &str, seed: u32, warnings: &mut Vec<String>) -> String {
    let mut rng = Mt::new(seed);
    let mut subs: Vec<(String, String)> = Vec::new();
    let mut out = Vec::new();
    for line in input.split("\r\n").flat_map(|l| l.split(['\r', '\n'])) {
        let mut line = line.to_string();
        if line.starts_with('#') {
            if let Some(rest) = line.strip_prefix("#define") {
                let rest = rest.trim_start();
                let (name, value) = match rest.split_once(char::is_whitespace) {
                    Some((n, v)) => (n.to_string(), v.to_string()),
                    None => (rest.to_string(), String::new()),
                };
                // "#define nome valor (float:a-b)" -> fica só o valor padrão
                let value = match value.rfind(" (") {
                    Some(i) if value.ends_with(')') && (value[i..].contains("float:") || value[i..].contains("int:")) => {
                        value[..i].to_string()
                    }
                    _ => value,
                };
                if value.contains(&name) {
                    warnings.push(format!("#define recursivo ignorado: {}", name));
                } else {
                    subs.retain(|(k, _)| *k != name);
                    subs.push((name, value));
                    // o Qt usa QMap: ordem alfabética das chaves
                    subs.sort_by(|a, b| a.0.cmp(&b.0));
                }
            } else {
                warnings.push(format!("comando de pré-processador não entendido: {}", line));
            }
        } else {
            let mut count = 0;
            let mut i = 0;
            while i < subs.len() {
                if count > 100 {
                    warnings.push("mais de 100 substituições recursivas".into());
                    break;
                }
                if line.contains(&subs[i].0) {
                    line = line.replace(&subs[i].0, &subs[i].1);
                    i = 0;
                    count += 1;
                } else {
                    i += 1;
                }
            }
        }
        // random[a,b]
        while let Some(start) = line.find("random[") {
            let Some(end_rel) = line[start..].find(']') else { break };
            let inner = &line[start + 7..start + end_rel];
            let Some((a, b)) = inner.split_once(',') else { break };
            let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) else { break };
            let r = rng.rand() * (b - a) + a;
            line.replace_range(start..start + end_rel + 1, &qt_number(r));
        }
        out.push(line);
    }
    out.join("\r\n")
}

// ---------------------------------------------------------------- tokenizador

#[derive(Clone, Debug, PartialEq)]
enum Sym {
    Rule,
    Set,
    LBrace,
    RBrace,
    More,
    Mul,
    Num { text: String, val: f64, int: Option<i64> },
    Op(String),
    Str(String),
    End,
}

fn tokenize(input: &str) -> Result<Vec<Sym>, String> {
    let ops = [
        "c", "reflect", "color", "blend", "a", "alpha", "matrix", "h", "hue", "sat", "b",
        "brightness", "v", "x", "y", "z", "rx", "ry", "rz", "s", "fx", "fy", "fz", "maxdepth",
        "weight", "md", "w",
    ];
    let chars: Vec<char> = format!("{} ", input).chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    let (mut in_multi, mut in_comment) = (false, false);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\r' || c == '\n' {
            in_comment = false;
        }
        if c == '#' && (i == 0 || chars[i - 1] == '\r' || chars[i - 1] == '\n') {
            in_comment = true;
            i += 2;
            continue;
        }
        if i + 1 < chars.len() {
            let n = chars[i + 1];
            if c == '*' && n == '/' {
                in_multi = false;
                i += 2;
                continue;
            }
            if c == '/' && n == '/' {
                in_comment = true;
                i += 2;
                continue;
            }
            if c == '/' && n == '*' {
                in_multi = true;
                i += 2;
                continue;
            }
        }
        if in_multi || in_comment {
            i += 1;
            continue;
        }
        if c == '[' {
            while i < chars.len() && chars[i] != ']' {
                cur.push(chars[i]);
                i += 1;
            }
            if i >= chars.len() {
                return Err("'[' sem ']' correspondente".into());
            }
            cur.push(']');
            words.push(std::mem::take(&mut cur));
        } else if c == '{' || c == '}' || c.is_whitespace() {
            let trimmed: String = cur.chars().filter(|c| !c.is_whitespace()).collect();
            if !trimmed.is_empty() {
                words.push(trimmed);
            }
            if c == '{' || c == '}' {
                words.push(c.to_string());
            }
            cur.clear();
        } else {
            cur.push(c);
        }
        i += 1;
    }
    let mut syms = Vec::new();
    for w in words {
        let l = w.to_lowercase();
        let first = w.chars().next().unwrap();
        let s = match l.as_str() {
            "rule" => Sym::Rule,
            "{" => Sym::LBrace,
            "}" => Sym::RBrace,
            ">" => Sym::More,
            "*" => Sym::Mul,
            "set" => Sym::Set,
            _ if "+-0123456789".contains(first) => {
                if w.matches('/').count() == 1 {
                    let (a, b) = w.split_once('/').unwrap();
                    match (a.parse::<i64>(), b.parse::<i64>()) {
                        (Ok(a), Ok(b)) if a != 0 && b != 0 => Sym::Num {
                            text: w.clone(),
                            val: a as f64 / b as f64,
                            int: None,
                        },
                        _ => return Err(format!("fração inválida: {}", w)),
                    }
                } else if let Ok(iv) = w.trim_start_matches('+').parse::<i64>() {
                    Sym::Num {
                        text: w.clone(),
                        val: iv as f64,
                        int: Some(iv),
                    }
                } else if let Ok(d) = w.parse::<f64>() {
                    Sym::Num {
                        text: w.clone(),
                        val: d,
                        int: None,
                    }
                } else {
                    return Err(format!("símbolo inválido: {}", w));
                }
            }
            _ if ops.contains(&l.as_str()) => {
                let long = match l.as_str() {
                    "md" => "maxdepth",
                    "w" => "weight",
                    "h" => "hue",
                    "b" => "brightness",
                    "a" => "alpha",
                    "c" => "color",
                    o => o,
                };
                Sym::Op(long.to_string())
            }
            _ => Sym::Str(l),
        };
        syms.push(s);
    }
    Ok(syms)
}

// ---------------------------------------------------------------- modelo

#[derive(Clone, Debug)]
pub struct Transformation {
    matrix: M4,
    delta_h: f64,
    scale_s: f64,
    scale_v: f64,
    scale_alpha: f64,
    absolute: bool,
    strength: f64,
    blend_hsv: V3,
}

impl Default for Transformation {
    fn default() -> Self {
        Transformation {
            matrix: M4::IDENTITY,
            delta_h: 0.0,
            scale_s: 1.0,
            scale_v: 1.0,
            scale_alpha: 1.0,
            absolute: false,
            strength: 0.0,
            blend_hsv: v3(0.0, 0.0, 0.0),
        }
    }
}

fn around(center: V3, m: M4) -> M4 {
    M4::translation(center.x, center.y, center.z)
        .mul(&m)
        .mul(&M4::translation(-center.x, -center.y, -center.z))
}

const SS_PI: f64 = 3.14159265;

impl Transformation {
    fn with_matrix(m: M4) -> Self {
        Transformation {
            matrix: m,
            ..Default::default()
        }
    }

    fn append(&mut self, t: &Transformation) {
        self.matrix = self.matrix.mul(&t.matrix);
        if !(t.absolute && self.absolute) {
            if t.absolute {
                self.absolute = true;
            }
            self.scale_alpha *= t.scale_alpha;
            self.delta_h += t.delta_h;
            self.scale_s *= t.scale_s;
            self.scale_v *= t.scale_v;
        } else {
            self.absolute = true;
            self.scale_alpha = t.scale_alpha;
            self.delta_h = t.delta_h;
            self.scale_s = t.scale_s;
            self.scale_v = t.scale_v;
        }
        if t.strength != 0.0 {
            self.strength = t.strength;
            self.blend_hsv = t.blend_hsv;
        }
    }

    fn apply(&self, s: &State, b: &mut BuildCtx) -> State {
        let mut s2 = s.clone();
        s2.matrix = s.matrix.mul(&self.matrix);
        if self.absolute {
            if self.delta_h > 360.0 {
                // color random
                let (h, sat, val) = b.draw_pool_color();
                s2.hsv = v3(h as f64, sat as f64 / 255.0, val as f64 / 255.0);
                s2.alpha = 1.0;
            } else {
                s2.hsv = v3(self.delta_h, self.scale_s, self.scale_v);
                s2.alpha = self.scale_alpha;
            }
        } else {
            let mut h = s2.hsv.x + self.delta_h;
            let sat = (s2.hsv.y * self.scale_s).clamp(0.0, 1.0);
            let v = (s2.hsv.z * self.scale_v).clamp(0.0, 1.0);
            let a = (s2.alpha * self.scale_alpha).clamp(0.0, 1.0);
            while h > 360.0 {
                h -= 360.0;
            }
            while h < 0.0 {
                h += 360.0;
            }
            s2.hsv = v3(h, sat, v);
            s2.alpha = a;
        }
        if self.strength != 0.0 {
            let bl = self.blend_hsv;
            let mut c = (s2.hsv + bl * self.strength) / (1.0 + self.strength);
            while c.x < 0.0 {
                c.x += 360.0;
            }
            while c.x > 360.0 {
                c.x -= 360.0;
            }
            c.y = c.y.clamp(0.0, 1.0);
            c.z = c.z.clamp(0.0, 1.0);
            s2.hsv = c;
        }
        s2
    }
}

#[derive(Clone, Debug)]
struct State {
    matrix: M4,
    hsv: V3,
    alpha: f64,
    /// Profundidade restante por regra (o QMap<Rule*,int> do Structure Synth).
    max_depths: Vec<(usize, i32)>,
    previous: Option<Box<(M4, V3, f64)>>,
    seed: i32,
}

impl Default for State {
    fn default() -> Self {
        State {
            matrix: M4::IDENTITY,
            hsv: v3(0.0, 1.0, 1.0),
            alpha: 1.0,
            max_depths: Vec::new(),
            previous: None,
            seed: 0,
        }
    }
}

impl State {
    fn get_depth(&self, rule: usize) -> Option<i32> {
        self.max_depths.iter().find(|(r, _)| *r == rule).map(|(_, d)| *d)
    }
    fn set_depth(&mut self, rule: usize, d: i32) {
        if let Some(e) = self.max_depths.iter_mut().find(|(r, _)| *r == rule) {
            e.1 = d;
        } else {
            self.max_depths.push((rule, d));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimKind {
    Box,
    Sphere,
    Cylinder,
    Mesh,
    Line,
    Dot,
    Grid,
    Template,
    Triangle,
}

#[derive(Clone, Debug)]
enum Action {
    Set(String, String),
    Call { loops: Vec<(i64, Transformation)>, rule: String, resolved: usize },
}

#[derive(Clone, Debug)]
struct CustomRule {
    actions: Vec<Action>,
    max_depth: i32,
    retirement: Option<(String, usize)>,
    weight: f64,
}

#[derive(Clone, Debug)]
enum Rule {
    Prim(PrimKind, Option<[V3; 3]>),
    Custom(CustomRule),
    Ambiguous(Vec<usize>),
}

/// Objeto final gerado (antes de virar cena de render).
#[derive(Clone, Debug)]
pub struct Obj {
    pub kind: PrimKind,
    pub matrix: M4,
    pub rgb: V3,
    pub alpha: f64,
    pub prev: Option<(M4, V3)>,
    pub tri: Option<[V3; 3]>,
}

/// Configurações de visualização vindas de "set" (câmera do Structure Synth e fundo).
#[derive(Clone, Debug, Default)]
pub struct ViewSettings {
    pub translation: Option<V3>,
    pub rotation: Option<M4>,
    pub scale: Option<f64>,
    pub pivot: Option<V3>,
    pub perspective_angle: Option<f64>,
    pub background: Option<V3>,
}

pub struct BuildResult {
    pub objects: Vec<Obj>,
    pub view: ViewSettings,
    pub warnings: Vec<String>,
    pub generations: u32,
}

// ---------------------------------------------------------------- parser

struct Parser {
    syms: Vec<Sym>,
    pos: usize,
    recurse_depth: bool,
}

impl Parser {
    fn sym(&self) -> &Sym {
        self.syms.get(self.pos).unwrap_or(&Sym::End)
    }
    fn adv(&mut self) {
        self.pos += 1;
    }
    fn num(&mut self, what: &str) -> Result<f64, String> {
        match self.sym().clone() {
            Sym::Num { val, .. } => {
                self.adv();
                Ok(val)
            }
            other => Err(format!("{}: esperava número, achei {:?}", what, other)),
        }
    }
    fn text(&self) -> String {
        match self.sym() {
            Sym::Num { text, .. } => text.clone(),
            Sym::Op(s) | Sym::Str(s) => s.clone(),
            Sym::Rule => "rule".into(),
            Sym::Set => "set".into(),
            Sym::LBrace => "{".into(),
            Sym::RBrace => "}".into(),
            Sym::More => ">".into(),
            Sym::Mul => "*".into(),
            Sym::End => "#END#".into(),
        }
    }

    fn transformation(&mut self) -> Result<Transformation, String> {
        let Sym::Op(ty) = self.sym().clone() else {
            return Err(format!("esperava transformação, achei {}", self.text()));
        };
        self.adv();
        let rad = |d: f64| d * SS_PI / 180.0;
        let t = match ty.as_str() {
            "x" => Transformation::with_matrix(M4::translation(self.num("x")?, 0.0, 0.0)),
            "y" => Transformation::with_matrix(M4::translation(0.0, self.num("y")?, 0.0)),
            "z" => Transformation::with_matrix(M4::translation(0.0, 0.0, self.num("z")?)),
            "rx" => Transformation::with_matrix(around(
                v3(0.0, 0.5, 0.5),
                M4::rotation(v3(1.0, 0.0, 0.0), rad(self.num("rx")?)),
            )),
            "ry" => Transformation::with_matrix(around(
                v3(0.5, 0.0, 0.5),
                M4::rotation(v3(0.0, 1.0, 0.0), rad(self.num("ry")?)),
            )),
            "rz" => Transformation::with_matrix(around(
                v3(0.5, 0.5, 0.0),
                M4::rotation(v3(0.0, 0.0, 1.0), rad(self.num("rz")?)),
            )),
            "hue" => Transformation {
                delta_h: self.num("hue")?,
                ..Default::default()
            },
            "sat" => Transformation {
                scale_s: self.num("sat")?,
                ..Default::default()
            },
            "brightness" => Transformation {
                scale_v: self.num("brightness")?,
                ..Default::default()
            },
            "alpha" => Transformation {
                scale_alpha: self.num("alpha")?,
                ..Default::default()
            },
            "color" => {
                let name = self.text();
                self.adv();
                if name.eq_ignore_ascii_case("random") {
                    Transformation {
                        delta_h: 1000.0,
                        absolute: true,
                        ..Default::default()
                    }
                } else {
                    let (r, g, b) = named_color(&name).ok_or(format!("cor inválida: {}", name))?;
                    let (h, s, v) = qt_hsv(r, g, b);
                    Transformation {
                        delta_h: h as f64,
                        scale_s: s as f64 / 255.0,
                        scale_v: v as f64 / 255.0,
                        scale_alpha: 1.0,
                        absolute: true,
                        ..Default::default()
                    }
                }
            }
            "blend" => {
                let name = self.text();
                self.adv();
                let (r, g, b) = named_color(&name).ok_or(format!("cor inválida: {}", name))?;
                let (h, s, v) = qt_hsv(r, g, b);
                let strength = self.num("blend")?;
                Transformation {
                    strength,
                    blend_hsv: v3(h as f64, s as f64 / 255.0, v as f64 / 255.0),
                    ..Default::default()
                }
            }
            "matrix" => {
                let mut v = [0.0; 9];
                for x in v.iter_mut() {
                    *x = self.num("matrix")?;
                }
                let mut m = M4::IDENTITY;
                for r in 0..3 {
                    for c in 0..3 {
                        m.m[r][c] = v[r * 3 + c];
                    }
                }
                Transformation::with_matrix(around(v3(0.5, 0.5, 0.5), m))
            }
            "s" => {
                let a = self.num("s")?;
                let (x, y, z) = if let Sym::Num { val, .. } = self.sym().clone() {
                    self.adv();
                    let c = self.num("s")?;
                    (a, val, c)
                } else {
                    (a, a, a)
                };
                Transformation::with_matrix(around(v3(0.5, 0.5, 0.5), M4::scale(x, y, z)))
            }
            "reflect" => {
                let n = v3(self.num("reflect")?, self.num("reflect")?, self.num("reflect")?).norm();
                let mut m = M4::IDENTITY;
                for r in 0..3 {
                    for c in 0..3 {
                        m.m[r][c] = (if r == c { 1.0 } else { 0.0 }) - 2.0 * n[r] * n[c];
                    }
                }
                Transformation::with_matrix(m)
            }
            "fx" => Transformation::with_matrix(around(v3(0.5, 0.5, 0.5), M4::scale(-1.0, 1.0, 1.0))),
            "fy" => Transformation::with_matrix(around(v3(0.5, 0.5, 0.5), M4::scale(1.0, -1.0, 1.0))),
            "fz" => Transformation::with_matrix(around(v3(0.5, 0.5, 0.5), M4::scale(1.0, 1.0, -1.0))),
            other => return Err(format!("transformação desconhecida: {}", other)),
        };
        Ok(t)
    }

    fn transformation_list(&mut self) -> Result<Transformation, String> {
        if *self.sym() != Sym::LBrace {
            return Err(format!("esperava '{{', achei {}", self.text()));
        }
        self.adv();
        let mut t = Transformation::default();
        while matches!(self.sym(), Sym::Op(_)) {
            let x = self.transformation()?;
            t.append(&x);
        }
        if *self.sym() != Sym::RBrace {
            return Err(format!("esperava '}}' ou transformação, achei {}", self.text()));
        }
        self.adv();
        Ok(t)
    }

    fn rule_name(&mut self) -> Result<String, String> {
        match self.sym().clone() {
            Sym::Str(s) => {
                self.adv();
                Ok(s.trim().to_string())
            }
            _ => Err(format!("esperava nome de regra, achei {}", self.text())),
        }
    }

    fn action(&mut self) -> Result<Action, String> {
        match self.sym().clone() {
            Sym::LBrace => {
                let t = self.transformation_list()?;
                let rule = self.rule_name()?;
                Ok(Action::Call {
                    loops: vec![(1, t)],
                    rule,
                    resolved: usize::MAX,
                })
            }
            Sym::Str(_) => {
                let rule = self.rule_name()?;
                Ok(Action::Call {
                    loops: vec![],
                    rule,
                    resolved: usize::MAX,
                })
            }
            Sym::Num { .. } => {
                let mut loops = Vec::new();
                while let Sym::Num { int, text, .. } = self.sym().clone() {
                    let count = int.ok_or(format!("contagem do laço deve ser inteira: {}", text))?;
                    self.adv();
                    if *self.sym() != Sym::Mul {
                        return Err(format!("esperava '*' depois de {}", text));
                    }
                    self.adv();
                    let t = self.transformation_list()?;
                    loops.push((count, t));
                }
                let rule = self.rule_name()?;
                Ok(Action::Call {
                    loops,
                    rule,
                    resolved: usize::MAX,
                })
            }
            _ => Err(format!("ação deve começar com número, nome de regra ou '{{': {}", self.text())),
        }
    }

    fn set_action(&mut self) -> Result<Action, String> {
        self.adv(); // set
        let key = match self.sym().clone() {
            Sym::Op(s) if s == "maxdepth" => {
                self.adv();
                s
            }
            Sym::Str(s) => {
                self.adv();
                s
            }
            _ => return Err(format!("nome de configuração inválido: {}", self.text())),
        };
        let value = self.text();
        self.adv();
        if key == "recursion" && value == "depth" {
            self.recurse_depth = true;
        }
        Ok(Action::Set(key, value))
    }

    fn rule(&mut self) -> Result<(String, CustomRule), String> {
        self.adv(); // rule
        let name = self.rule_name()?;
        let mut cr = CustomRule {
            actions: vec![],
            max_depth: -1,
            retirement: None,
            weight: 1.0,
        };
        while let Sym::Op(op) = self.sym().clone() {
            self.adv();
            match op.as_str() {
                "weight" => cr.weight = self.num("weight")?,
                "maxdepth" => {
                    let int = match self.sym() {
                        Sym::Num { int: Some(i), .. } => *i,
                        _ => return Err("maxdepth espera inteiro".into()),
                    };
                    self.adv();
                    cr.max_depth = int as i32;
                    if *self.sym() == Sym::More {
                        self.adv();
                        let r = self.rule_name()?;
                        cr.retirement = Some((r, usize::MAX));
                    }
                }
                other => return Err(format!("modificador de regra inesperado: {}", other)),
            }
        }
        if *self.sym() != Sym::LBrace {
            return Err(format!("esperava '{{' depois do nome da regra, achei {}", self.text()));
        }
        self.adv();
        loop {
            match self.sym() {
                Sym::Set => {
                    let a = self.set_action()?;
                    cr.actions.push(a);
                }
                Sym::LBrace | Sym::Str(_) | Sym::Num { .. } => {
                    let a = self.action()?;
                    cr.actions.push(a);
                }
                _ => break,
            }
        }
        if *self.sym() != Sym::RBrace {
            return Err(format!("regra deve terminar com '}}', achei {}", self.text()));
        }
        self.adv();
        Ok((name, cr))
    }
}

pub struct RuleSet {
    rules: Vec<Rule>,
    names: HashMap<String, usize>,
    top: usize,
    depth_first: bool,
}

pub fn parse(src: &str, seed: u32, warnings: &mut Vec<String>) -> Result<RuleSet, String> {
    let pre = preprocess(src, seed, warnings);
    let syms = tokenize(&pre)?;
    let mut p = Parser {
        syms,
        pos: 0,
        recurse_depth: false,
    };
    let mut rules: Vec<Rule> = vec![
        Rule::Prim(PrimKind::Box, None),
        Rule::Prim(PrimKind::Sphere, None),
        Rule::Prim(PrimKind::Cylinder, None),
        Rule::Prim(PrimKind::Mesh, None),
        Rule::Prim(PrimKind::Line, None),
        Rule::Prim(PrimKind::Dot, None),
        Rule::Prim(PrimKind::Grid, None),
        Rule::Prim(PrimKind::Template, None),
    ];
    let mut names: HashMap<String, usize> = [
        "box", "sphere", "cylinder", "mesh", "line", "dot", "grid", "template",
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| (n.to_string(), i))
    .collect();
    let top = rules.len();
    let mut top_rule = CustomRule {
        actions: vec![],
        max_depth: -1,
        retirement: None,
        weight: 1.0,
    };
    rules.push(Rule::Custom(CustomRule {
        actions: vec![],
        max_depth: -1,
        retirement: None,
        weight: 1.0,
    }));
    loop {
        match p.sym() {
            Sym::Rule => {
                let (name, cr) = p.rule()?;
                match names.get(&name).copied() {
                    None => {
                        rules.push(Rule::Custom(cr));
                        names.insert(name, rules.len() - 1);
                    }
                    Some(idx) => match &rules[idx] {
                        Rule::Prim(..) => {
                            return Err(format!("já existe uma primitiva chamada '{}'", name))
                        }
                        Rule::Custom(_) => {
                            // vira ambígua: a antiga e a nova
                            let old = std::mem::replace(&mut rules[idx], Rule::Ambiguous(vec![]));
                            rules.push(old);
                            let a = rules.len() - 1;
                            rules.push(Rule::Custom(cr));
                            let b = rules.len() - 1;
                            rules[idx] = Rule::Ambiguous(vec![a, b]);
                        }
                        Rule::Ambiguous(_) => {
                            rules.push(Rule::Custom(cr));
                            let n = rules.len() - 1;
                            if let Rule::Ambiguous(v) = &mut rules[idx] {
                                v.push(n);
                            }
                        }
                    },
                }
            }
            Sym::Set => {
                let a = p.set_action()?;
                top_rule.actions.push(a);
            }
            Sym::LBrace | Sym::Str(_) | Sym::Num { .. } => {
                let a = p.action()?;
                top_rule.actions.push(a);
            }
            Sym::End => break,
            _ => {
                return Err(format!(
                    "símbolo inesperado no nível de cima (só RULE e SET): {}",
                    p.text()
                ))
            }
        }
    }
    rules[top] = Rule::Custom(top_rule);

    // resolve nomes (inclusive "box::classe" e "triangle[...]")
    let resolve = |name: &str, rules: &mut Vec<Rule>, names: &mut HashMap<String, usize>| -> Result<usize, String> {
        if let Some(&i) = names.get(name) {
            return Ok(i);
        }
        if let Some((base, _class)) = name.split_once("::") {
            let &i = names.get(base).ok_or(format!("regra base desconhecida: {}", name))?;
            if !matches!(rules[i], Rule::Prim(..)) {
                return Err(format!("só primitivas aceitam classe: {}", name));
            }
            names.insert(name.to_string(), i);
            return Ok(i);
        }
        if let Some(inner) = name.strip_prefix("triangle[").and_then(|s| s.strip_suffix(']')) {
            let pts: Vec<V3> = inner
                .split(';')
                .map(|p| {
                    let c: Vec<f64> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    if c.len() == 3 {
                        Ok(v3(c[0], c[1], c[2]))
                    } else {
                        Err(format!("triângulo inválido: {}", name))
                    }
                })
                .collect::<Result<_, _>>()?;
            if pts.len() != 3 {
                return Err(format!("triângulo inválido: {}", name));
            }
            rules.push(Rule::Prim(PrimKind::Triangle, Some([pts[0], pts[1], pts[2]])));
            names.insert(name.to_string(), rules.len() - 1);
            return Ok(rules.len() - 1);
        }
        Err(format!("regra desconhecida: {}", name))
    };
    for i in 0..rules.len() {
        if let Rule::Custom(cr) = rules[i].clone() {
            let mut cr = cr;
            for a in cr.actions.iter_mut() {
                if let Action::Call { rule, resolved, .. } = a {
                    *resolved = resolve(rule, &mut rules, &mut names)?;
                }
            }
            if let Some((r, res)) = &mut cr.retirement {
                *res = resolve(r, &mut rules, &mut names)?;
            }
            rules[i] = Rule::Custom(cr);
        }
    }
    Ok(RuleSet {
        rules,
        names,
        top,
        depth_first: p.recurse_depth,
    })
}

// ---------------------------------------------------------------- construtor

#[derive(Clone)]
struct RuleState {
    rule: usize,
    state: State,
}

struct BuildCtx {
    geometry: Mt,
    color: Mt,
    pool: ColorPool,
    max_generations: i64,
    max_objects: i64,
    objects: i64,
    min_dim: f64,
    max_dim: f64,
    sync_random: bool,
    initial_seed: i32,
    state: State,
    next: Vec<RuleState>,
    out: Vec<Obj>,
    view: ViewSettings,
    warnings: Vec<String>,
    depth_first: bool,
}

#[derive(Clone)]
enum ColorPool {
    RandomHue,
    Grey,
    RandomRgb,
    List(Vec<(i32, i32, i32)>),
}

impl BuildCtx {
    fn set_seed(&mut self, seed: i32) {
        self.geometry.seed(seed as u32);
        self.color.seed(seed as u32);
    }

    fn draw_pool_color(&mut self) -> (i32, i32, i32) {
        match &self.pool {
            ColorPool::RandomHue => {
                let h = self.color.rand_int(359) as i32;
                (h, 255, 255)
            }
            ColorPool::Grey => {
                let r = self.color.rand_int(255) as u8;
                qt_hsv(r, r, r)
            }
            ColorPool::RandomRgb => {
                let r = self.color.rand_int(255) as u8;
                let g = self.color.rand_int(255) as u8;
                let b = self.color.rand_int(255) as u8;
                qt_hsv(r, g, b)
            }
            ColorPool::List(l) => {
                let l = l.clone();
                let i = self.color.rand_int(l.len() as u32 - 1) as usize;
                l[i]
            }
        }
    }

    fn warn(&mut self, w: String) {
        if !self.warnings.contains(&w) {
            self.warnings.push(w);
        }
    }

    fn set_command(&mut self, rs: &mut RuleSet, key: &str, value: &str, current: Option<&mut State>) -> Result<(), String> {
        let vec3 = |s: &str| -> Option<V3> {
            let v: Vec<f64> = s
                .trim_matches(|c| c == '[' || c == ']')
                .split_whitespace()
                .filter_map(|x| x.parse().ok())
                .collect();
            (v.len() == 3).then(|| v3(v[0], v[1], v[2]))
        };
        match key {
            k if k.starts_with("raytracer::") => {}
            "maxdepth" => {
                let i: i64 = value.parse().map_err(|_| format!("maxdepth espera inteiro: {}", value))?;
                self.max_generations = i;
                if self.depth_first && i > 0 {
                    rs.set_rules_max_depth(i as i32);
                }
            }
            "maxobjects" => {
                self.max_objects = value.parse().map_err(|_| format!("maxobjects espera inteiro: {}", value))?;
            }
            "minsize" => self.min_dim = value.parse().map_err(|_| "minsize espera número".to_string())?,
            "maxsize" => self.max_dim = value.parse().map_err(|_| "maxsize espera número".to_string())?,
            "colorpool" => {
                let v = value.to_lowercase();
                self.pool = if v == "randomhue" {
                    ColorPool::RandomHue
                } else if v == "greyscale" || v == "grayscale" {
                    ColorPool::Grey
                } else if v == "randomrgb" {
                    ColorPool::RandomRgb
                } else if let Some(list) = v.strip_prefix("list:") {
                    ColorPool::List(
                        list.split(',')
                            .map(|c| named_color(c).map(|(r, g, b)| qt_hsv(r, g, b)).ok_or(format!("cor inválida: {}", c)))
                            .collect::<Result<_, _>>()?,
                    )
                } else {
                    return Err(format!("colorpool não suportado: {}", value));
                };
            }
            "recursion" | "opengl" | "template" => {}
            "rng" => {
                if value.eq_ignore_ascii_case("old") {
                    self.warn("set rng old (rand() do C) não é reproduzível aqui; usando o Mersenne Twister".into());
                }
            }
            "syncrandom" => self.sync_random = value.eq_ignore_ascii_case("true"),
            "seed" => {
                if value.eq_ignore_ascii_case("initial") {
                    if self.initial_seed == 0 {
                        self.initial_seed = self.geometry.next_u32() as i32;
                    }
                    if let Some(c) = current {
                        c.seed = self.initial_seed;
                    }
                    self.state.seed = self.initial_seed;
                } else {
                    let i: i32 = value.parse().map_err(|_| format!("seed espera inteiro: {}", value))?;
                    self.set_seed(i);
                }
            }
            "background" => {
                if let Some((r, g, b)) = named_color(value) {
                    self.view.background = Some(v3(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0));
                } else {
                    return Err(format!("cor de fundo inválida: {}", value));
                }
            }
            "scale" => self.view.scale = value.parse().ok(),
            "translation" => self.view.translation = vec3(value),
            "pivot" => self.view.pivot = vec3(value),
            "rotation" => {
                let v: Vec<f64> = value
                    .trim_matches(|c| c == '[' || c == ']')
                    .split_whitespace()
                    .filter_map(|x| x.parse().ok())
                    .collect();
                if v.len() == 9 {
                    let mut m = M4::IDENTITY;
                    for r in 0..3 {
                        for c in 0..3 {
                            m.m[r][c] = v[r * 3 + c];
                        }
                    }
                    self.view.rotation = Some(m);
                }
            }
            "perspective-angle" => self.view.perspective_angle = value.parse().ok(),
            other => return Err(format!("comando set desconhecido: {}", other)),
        }
        Ok(())
    }
}

impl RuleSet {
    fn set_rules_max_depth(&mut self, d: i32) {
        for r in self.rules.iter_mut() {
            if let Rule::Custom(cr) = r {
                if cr.max_depth <= 0 {
                    cr.max_depth = d;
                }
            }
        }
    }

    pub fn rule_count(&self) -> usize {
        self.names.len()
    }

    fn apply_rule(&mut self, idx: usize, b: &mut BuildCtx) -> Result<(), String> {
        match self.rules[idx].clone() {
            Rule::Prim(kind, tri) => {
                if kind == PrimKind::Template {
                    return Ok(());
                }
                b.objects += 1;
                let st = &b.state;
                b.out.push(Obj {
                    kind,
                    matrix: st.matrix,
                    rgb: hsv_to_rgb(st.hsv),
                    alpha: st.alpha,
                    prev: st.previous.as_ref().map(|p| (p.0, hsv_to_rgb(p.1))),
                    tri,
                });
                Ok(())
            }
            Rule::Ambiguous(list) => {
                let weights: Vec<f64> = list
                    .iter()
                    .map(|&i| match &self.rules[i] {
                        Rule::Custom(c) => c.weight,
                        _ => 1.0,
                    })
                    .collect();
                let total: f64 = weights.iter().sum();
                let random = total * b.geometry.rand();
                let mut acc = 0.0;
                for (k, &i) in list.iter().enumerate() {
                    acc += weights[k];
                    if random <= acc {
                        return self.apply_rule(i, b);
                    }
                }
                self.apply_rule(*list.last().unwrap(), b)
            }
            Rule::Custom(cr) => {
                let mut new_depth = -1;
                if cr.max_depth != -1 {
                    match b.state.get_depth(idx) {
                        None => new_depth = cr.max_depth - 1,
                        Some(depth) => {
                            if depth <= 0 {
                                if let Some((_, ret)) = cr.retirement {
                                    b.state.set_depth(idx, cr.max_depth);
                                    self.apply_rule(ret, b)?;
                                }
                                return Ok(());
                            }
                            new_depth = depth - 1;
                        }
                    }
                }
                for a in &cr.actions {
                    let calling = if cr.max_depth != -1 { Some((idx, new_depth)) } else { None };
                    self.apply_action(a, b, calling)?;
                }
                Ok(())
            }
        }
    }

    fn apply_action(&mut self, a: &Action, b: &mut BuildCtx, calling: Option<(usize, i32)>) -> Result<(), String> {
        match a {
            Action::Set(k, v) => {
                let mut cur = b.state.clone();
                b.set_command(self, k, v, Some(&mut cur))?;
                if k == "seed" && v.eq_ignore_ascii_case("initial") {
                    b.state.seed = cur.seed;
                }
                Ok(())
            }
            Action::Call { loops, resolved, .. } => {
                let s = b.state.clone();
                if loops.is_empty() {
                    let mut s = s;
                    if let Some((r, d)) = calling {
                        s.set_depth(r, d);
                    }
                    b.next.push(RuleState { rule: *resolved, state: s });
                    return Ok(());
                }
                let mut counters = vec![1i64; loops.len()];
                loop {
                    let mut s0 = s.clone();
                    s0.previous = Some(Box::new((s.matrix, s.hsv, s.alpha)));
                    for (i, (_, t)) in loops.iter().enumerate() {
                        for _ in 0..counters[i] {
                            s0 = t.apply(&s0, b);
                        }
                    }
                    if let Some((r, d)) = calling {
                        s0.set_depth(r, d);
                    }
                    b.next.push(RuleState { rule: *resolved, state: s0 });
                    counters[0] += 1;
                    let mut done = false;
                    for i in 0..counters.len() {
                        if counters[i] > loops[i].0 {
                            if i == counters.len() - 1 {
                                done = true;
                            } else {
                                counters[i] = 1;
                                counters[i + 1] += 1;
                            }
                        }
                    }
                    if done {
                        break;
                    }
                }
                Ok(())
            }
        }
    }
}

fn size_check(b: &BuildCtx) -> Option<bool> {
    if b.max_dim != 0.0 || b.min_dim != 0.0 {
        let m = &b.state.matrix;
        let l = (m.point(v3(1.0, 1.0, 1.0)) - m.point(v3(0.0, 0.0, 0.0))).len();
        if b.max_dim != 0.0 && l > b.max_dim {
            return Some(true);
        }
        if b.min_dim != 0.0 && l < b.min_dim {
            return Some(false);
        }
    }
    None
}

/// Constrói a estrutura. `seed` é o número da caixa "Seed" do Structure Synth (padrão 1).
pub fn build(src: &str, seed: u32, max_objects_override: Option<i64>) -> Result<BuildResult, String> {
    let mut warnings = Vec::new();
    let mut rs = parse(src, seed, &mut warnings)?;
    let mut b = BuildCtx {
        geometry: Mt::new(0),
        color: Mt::new(0),
        pool: ColorPool::RandomHue,
        max_generations: 1000,
        max_objects: 100000,
        objects: 0,
        min_dim: 0.0,
        max_dim: 0.0,
        sync_random: false,
        initial_seed: 0,
        state: State::default(),
        next: Vec::new(),
        out: Vec::new(),
        view: ViewSettings::default(),
        warnings,
        depth_first: rs.depth_first,
    };
    b.set_seed(seed as i32);
    let mut generation = 0i64;
    let mut stack = vec![RuleState {
        rule: rs.top,
        state: State::default(),
    }];
    let mut terminated = (0u64, 0u64);

    if rs.depth_first {
        if b.max_generations > 0 {
            rs.set_rules_max_depth(b.max_generations as i32);
        }
        let mut list: std::collections::VecDeque<RuleState> = stack.into_iter().collect();
        while !list.is_empty() && b.objects < max_objects_override.unwrap_or(b.max_objects) {
            generation += 1;
            b.next.clear();
            let mut first = list.pop_front().unwrap();
            if first.state.seed != 0 {
                b.set_seed(first.state.seed);
                first.state.seed = b.geometry.next_u32() as i32;
            }
            b.state = first.state.clone();
            match size_check(&b) {
                Some(true) => {
                    terminated.0 += 1;
                    continue;
                }
                Some(false) => {
                    terminated.1 += 1;
                    continue;
                }
                None => {}
            }
            rs.apply_rule(first.rule, &mut b)?;
            for r in b.next.drain(..).rev() {
                list.push_front(r);
            }
        }
    } else {
        if b.sync_random {
            b.geometry.next_u32();
        }
        loop {
            let max_objects = max_objects_override.unwrap_or(b.max_objects);
            if stack.is_empty()
                || generation >= b.max_generations
                || b.objects >= max_objects
                || stack.len() as i64 >= max_objects
            {
                break;
            }
            let sync_seed = b.geometry.next_u32() as i32;
            generation += 1;
            b.next.clear();
            for i in 0..stack.len() {
                if stack[i].state.seed != 0 {
                    b.set_seed(stack[i].state.seed);
                    stack[i].state.seed = b.geometry.next_u32() as i32;
                }
                b.state = stack[i].state.clone();
                if b.sync_random {
                    b.set_seed(sync_seed);
                }
                match size_check(&b) {
                    Some(true) => {
                        terminated.0 += 1;
                        continue;
                    }
                    Some(false) => {
                        terminated.1 += 1;
                        continue;
                    }
                    None => {}
                }
                let rule = stack[i].rule;
                rs.apply_rule(rule, &mut b)?;
            }
            stack = std::mem::take(&mut b.next);
        }
    }
    let mut warnings = b.warnings;
    if b.objects >= max_objects_override.unwrap_or(b.max_objects) {
        warnings.push(format!("parou no limite de objetos ({})", b.max_objects));
    }
    if terminated.0 + terminated.1 > 0 {
        warnings.push(format!(
            "ramos cortados por tamanho: {} grandes, {} pequenos",
            terminated.0, terminated.1
        ));
    }
    Ok(BuildResult {
        objects: b.out,
        view: b.view,
        warnings,
        generations: generation as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_do_qt() {
        assert_eq!(qt_hsv(255, 255, 255), (-1, 0, 255));
        assert_eq!(qt_hsv(255, 0, 0), (0, 255, 255));
        assert_eq!(qt_hsv(0xdd, 0xdd, 0xdd), (-1, 0, 221));
    }

    #[test]
    fn numero_do_qt() {
        assert_eq!(qt_number(0.5), "0.5");
        assert_eq!(qt_number(1.23456789), "1.23457");
        assert_eq!(qt_number(-2.0), "-2");
        assert_eq!(qt_number(123456.7), "123457");
    }

    #[test]
    fn cubo_mestre_conta_objetos() {
        // Master Cube: 1 piso + 1+8+64+512+4096 cubos (parada pelo tamanho da pilha).
        let src = "set maxdepth 9\n{z 1 s 280 280 1 color #ffffff } box\n{hue 18 sat 0.7 } R1\nrule R1 {\n { x 1 y 0 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x -1 y 0 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x 0 y 1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x 0 y -1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x 1 y -1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x -1 y -1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x 1 y 1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n { x -1 y 1 z 0.25 s 0.5 sat 0.7 hue 10} R1\n box\n}\n";
        let r = build(src, 1, None).unwrap();
        assert_eq!(r.objects.len(), 4682);
        // primeiro nível: hsv (18, 0.7, 1) -> (1, 0.51, 0.3)
        let lvl1 = r.objects.iter().find(|o| (o.matrix.m[0][0] - 1.0).abs() < 1e-9).unwrap();
        assert!((lvl1.rgb.y - 0.51).abs() < 1e-6 && (lvl1.rgb.z - 0.3).abs() < 1e-6);
    }
}
