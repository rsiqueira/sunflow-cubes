//! Standalone browser build. Each edit gets a fresh worker and WebAssembly instance.
#![allow(dead_code)]
mod build;
mod es;
mod math;
mod mt;
mod preview;
mod scene;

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

fn generate(source: &[u8]) -> Result<Vec<u8>, String> {
    let built = es::build(std::str::from_utf8(source).map_err(|_| "UTF-8")?, 1, None)?;
    if built.objects.is_empty() || built.objects.len() > 50000 {
        return Err("count".into());
    }
    if built.objects.iter().any(|o| !matches!(o.kind, es::PrimKind::Box | es::PrimKind::Sphere)) {
        return Err("shape".into());
    }
    let opts = build::ConvertOpts { grids: false, grid_width: 0.05, ao_samples: 16, ao_dist: 6.0 };
    let scene = build::objects_to_scene(&built.objects, &opts, &mut Vec::new());
    // The interactive camera overrides the CUB1 header in the editor.
    let camera = build::ss_camera(&built.view, 1.);
    preview::encode(&scene, &camera).map_err(|e| e.to_string())
}

#[no_mangle]
pub extern "C" fn compile() -> i32 {
    BUFFER.with_borrow_mut(|data| match generate(data) {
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
