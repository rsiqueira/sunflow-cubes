//! Standalone browser build. Each edit gets a fresh worker and WebAssembly instance.
#![allow(dead_code)]
mod build;
mod es;
mod math;
mod mt;
mod preview;
mod scene;

use math::v3;
use std::cell::RefCell;

thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn input(length: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|data| {
        data.resize(length, 0);
        data.as_mut_ptr()
    })
}

fn generate(source: &[u8], seed: u32) -> Result<Vec<u8>, String> {
    let built = es::build(std::str::from_utf8(source).map_err(|_| "UTF-8")?, seed, None)?;
    if built.objects.len() > 50_000 { return Err("count".into()); }
    let scene = build::browser_scene(&built.objects, true)?;
    // Apply keeps the interactive camera, but the gallery uses the CUB1 up
    // vector to orient geometry. Editor coordinates always use the XY floor.
    let camera = scene::Camera {
        eye: v3(0., -20., 0.),
        target: v3(0., 0., 0.),
        up: v3(0., 0., 1.),
        fov: 29.,
        aspect: 1.,
    };
    preview::encode(&scene, &camera).map_err(|e| e.to_string())
}

#[no_mangle]
pub extern "C" fn compile(seed: u32) -> i32 {
    BUFFER.with_borrow_mut(|data| match generate(data, seed) {
        Ok(bytes) => {
            *data = bytes;
            data.len() as i32
        }
        Err(error) => {
            *data = error.into_bytes();
            -(data.len() as i32)
        }
    })
}

#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    BUFFER.with_borrow(|data| data.as_ptr())
}
