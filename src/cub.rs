//! Load the same compact CUB1 geometry that the gallery displays.
use super::*;
use scene::{Prim, Shape};

const HEADER: usize = 48;
const STRIDE: usize = 52;
pub const LIMIT: usize = HEADER + 110_000 * STRIDE;

#[cfg(not(target_arch = "wasm32"))]
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    flate2::read::GzDecoder::new(file).take(LIMIT as u64 + 1)
        .read_to_end(&mut data).map_err(|e| e.to_string())?;
    Ok(data)
}

pub fn load(data: &[u8], args: &Args, w: u32, h: u32) -> Result<(Scene, Camera), String> {
    let invalid = "arquivo CUB1 inválido";
    if !data.starts_with(b"CUB1") || data.len() <= HEADER || data.len() > LIMIT
        || (data.len()-HEADER) % STRIDE != 0 { return Err(invalid.into()); }
    let float = |i| f32::from_le_bytes(data[i..i+4].try_into().unwrap()) as f64;
    let vector = |i| v3(float(i), float(i+4), float(i+8));
    let up = vector(28);
    // Normalize older Structure Synth axes to the studio's Z-up coordinates.
    let orient = |v: V3| {
        if up.z < 0. { v3(v.x,-v.y,-v.z) }
        else if up.y == 1. && up.z == 0. { v3(v.x,-v.z,v.y) }
        else { v }
    };
    let mut cam = Camera {
        eye: orient(vector(4)), target: orient(vector(16)), up: orient(up),
        fov: args.f("--fov")?.unwrap_or(float(40)), aspect: w as f64 / h as f64,
    };
    apply_camera_overrides(args, &mut cam)?;
    let skip = args.get("--cub-floor-index").map(|v| v.parse::<usize>().map_err(|_| invalid)).transpose()?;
    let mut scene = Scene::default();
    let mut palette = std::collections::HashMap::new();
    for (index, i) in (HEADER..data.len()).step_by(STRIDE).enumerate() {
        if Some(index) == skip { continue }
        let mut m = math::M4::IDENTITY;
        for col in 0..4 {
            let v = orient(vector(i+12*col));
            if !v.len().is_finite() { return Err(invalid.into()); }
            m.m[0][col] = v.x;
            m.m[1][col] = v.y;
            m.m[2][col] = v.z;
        }
        let shape = match data[i+51] {
            0 => Shape::Box { m },
            1 => Shape::Sphere { c: m.col(3), r: m.col(0).len() },
            _ => return Err(invalid.into()),
        };
        let mat = *palette.entry(&data[i+48..i+51]).or_insert_with(|| {
            let rgb = |j: usize| srgb_to_linear(data[i+j] as f64 / 255.);
            let color = v3(rgb(48),rgb(49),rgb(50));
            scene.materials.push(Material::Diffuse { color });
            scene.materials.len()-1
        });
        scene.prims.push(Prim { shape, mat });
    }
    if scene.prims.is_empty() { return Err(invalid.into()); }
    Ok((scene,cam))
}
