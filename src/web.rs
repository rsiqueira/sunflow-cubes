//! One renderer per browser worker. Only structured gallery settings and scene
//! text enter this module. No files or operating system commands are involved.
use super::*;
use std::cell::RefCell;

struct Job {
    scene: Scene,
    camera: Camera,
    accel: Accel,
    opts: RenderOpts,
    full: (u32, u32, u32),
}

thread_local! {
    static DATA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
}

#[no_mangle]
pub extern "C" fn input(size: usize) -> *mut u8 {
    if size > cub::LIMIT + 8192 {
        return std::ptr::null_mut();
    }
    DATA.with_borrow_mut(|data| {
        data.resize(size, 0);
        data.as_mut_ptr()
    })
}

fn setup(input: &[u8]) -> Result<Job, String> {
    let split = input.iter().position(|&b| b==b'\n').ok_or("input")?;
    if split > 8192 { return Err("input".into()); }
    let options = std::str::from_utf8(&input[..split]).map_err(|_| "UTF-8")?;
    let source = &input[split+1..];
    let args = Args::parse(options.split_ascii_whitespace().map(String::from).collect());
    let (w, h) = size_arg(&args, (0, 0))?;
    if !(2..=4096).contains(&w) || !(2..=4096).contains(&h) {
        return Err("size".into());
    }
    let (mut scene, camera) = match args.pos.first().map(String::as_str) {
        Some("kite") if args.get("--grid") == Some("10") && args.get("--length") == Some("132") => {
            let (scene, cam, ..) = kite_scene(&args)?;
            (scene, cam)
        }
        Some("render") if args.pos.get(1).is_some_and(|file| file.ends_with(".cub")) => {
            cub::load(source, &args, w, h)?
        }
        Some("render") => {
            if source.len() > 300_000 { return Err("source".into()); }
            let source = std::str::from_utf8(source).map_err(|_| "UTF-8")?;
            let built = render_script(&args, source, 1, None)?;
            if built.objects.is_empty() || built.objects.len() > 50_001 {
                return Err("objects".into());
            }
            let opts = build::ConvertOpts {
                grids: false,
                grid_width: 0.05,
                ao_samples: 16,
                ao_dist: 6.0,
            };
            let scene = build::objects_to_scene(&built.objects, &opts, &mut Vec::new());
            let cam = camera_for_generated(&args, &scene, &built.view, w, h, false)?;
            (scene, cam)
        }
        _ => return Err("scene".into()),
    };
    let (opts, _) = prepare(&args, &mut scene, &camera, w, h)?.ok_or("settings")?;
    if !(1..=4).contains(&opts.aa_side) || !(0.0..=1.0).contains(&opts.ao_mul) {
        return Err("samples".into());
    }
    let (accel, _) = Accel::build(&scene);
    let full = (w, h, opts.aa_side);
    Ok(Job { scene, camera, accel, opts, full })
}

#[no_mangle]
pub extern "C" fn start() -> u32 {
    let result = DATA.with_borrow(|data| setup(data));
    match result {
        Ok(job) => {
            JOB.set(Some(job));
            render::TILE as u32
        }
        Err(_) => 0,
    }
}

// Sample the same camera with a coarser grid for a fast first pass.
#[no_mangle]
pub extern "C" fn tile(x: u32, y: u32, scale: u32) -> *const u8 {
    JOB.with_borrow_mut(|job| {
        let job = job.as_mut().unwrap();
        let (w, h, aa) = job.full;
        let opts = &mut job.opts;
        opts.width = w.div_ceil(scale).max(2);
        opts.height = h.div_ceil(scale).max(2);
        opts.aa_side = if scale == 1 { aa } else { 1 };
        let ctx = render::context(&job.scene, &job.camera, &job.accel, opts);
        let bytes = render::tile_rgb(&ctx, x.into(), y.into());
        let ptr = bytes.as_ptr();
        DATA.set(bytes);
        ptr
    })
}
