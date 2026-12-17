//! Fluxo CUB1 (gzip, little endian). A câmera ocupa 11 floats após a assinatura.
//! Cada instância tem 4 colunas de 3 floats, RGB de 8 bits e tipo (0 caixa, 1 esfera).
use crate::math::M4;
use crate::scene::{Camera, Scene, Shape};
#[cfg(not(target_arch = "wasm32"))]
use flate2::{write::GzEncoder, Compression};
use std::io;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};

pub(crate) fn encode(scene: &Scene, cam: &Camera) -> io::Result<Vec<u8>> {
    let mut data = b"CUB1".to_vec();
    for v in [cam.eye, cam.target, cam.up] {
        for n in [v.x, v.y, v.z] {
            data.extend((n as f32).to_le_bytes());
        }
    }
    for n in [cam.fov, cam.aspect] {
        data.extend((n as f32).to_le_bytes());
    }
    for p in &scene.prims {
        let (m, kind) = match p.shape {
            Shape::Box { m } => (m, 0),
            Shape::Sphere { c, r } => (M4::translation(c.x, c.y, c.z).mul(&M4::scale(r, r, r)), 1),
            Shape::Mesh { .. } => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "prévia aceita apenas caixas e esferas",
                ))
            }
        };
        for i in 0..4 {
            let v = m.col(i);
            for n in [v.x, v.y, v.z] {
                data.extend((n as f32).to_le_bytes());
            }
        }
        data.extend(scene.materials[p.mat].hex().unwrap_or([0; 3]));
        data.push(kind);
    }
    Ok(data)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write(scene: &Scene, cam: &Camera, path: &Path) -> io::Result<()> {
    use io::Write;
    let data = encode(scene, cam)?;
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(&data)?;
    fs::write(path, gzip.finish()?)?;
    eprintln!("{} instâncias → {}", scene.prims.len(), path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        math::v3,
        scene::{Material, Prim},
    };

    #[test]
    fn layout_read_by_viewer() {
        let cam = Camera {
            eye: v3(1., 2., 3.),
            target: v3(0., 0., 0.),
            up: v3(0., 1., 0.),
            fov: 50.,
            aspect: 1.5,
        };
        let mut scene = Scene::default();
        scene.materials.push(Material::Diffuse {
            color: v3(1., 0., 0.),
        });
        scene.prims.push(Prim {
            mat: 0,
            shape: Shape::Box {
                m: M4::translation(2., 3., 4.),
            },
        });
        scene.prims.push(Prim {
            mat: 0,
            shape: Shape::Sphere { c: cam.eye, r: 0.5 },
        });
        let b = encode(&scene, &cam).unwrap();
        let float = |at: usize| f32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        assert_eq!(&b[..4], b"CUB1");
        assert_eq!(b.len(), 48 + 52 * 2);
        assert_eq!((float(40), float(44)), (50., 1.5));
        assert_eq!((float(84), float(88), float(92)), (2., 3., 4.));
        assert_eq!(&b[96..100], &[255, 0, 0, 0]);
        assert_eq!((float(100), float(136), b[151]), (0.5, 1., 1));
    }
}
