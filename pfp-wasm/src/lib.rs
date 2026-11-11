//! WASM ABI for the BallsMaker renderer — plain extern "C" fns, no
//! wasm-bindgen. JS calls `pfp_render`, reads `pfp_len` bytes from
//! the returned pointer, and the buffer stays valid until the next
//! call. `pfp_scratch` gives JS a writable buffer so it can feed a
//! name to `pfp_name_seed`.

use std::cell::RefCell;
use verity_pfp::Fill;

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

const SCRATCH_MAX: usize = 1024;
static mut SCRATCH: [u8; SCRATCH_MAX] = [0; SCRATCH_MAX];

/// `hue` is the ABI's fill code: `< -1.5` → ink, `< 0` → seeded
/// colour, `>= 0` → that hue in degrees. The site's slider mirrors
/// these thresholds — change them together.
fn fill(hue: f64) -> Fill {
    if hue < -1.5 {
        Fill::Ink
    } else if hue < 0.0 {
        Fill::Auto
    } else {
        Fill::Hue(hue)
    }
}

/// Render an avatar SVG; `eyes != 0` draws eyes, `dark != 0`
/// inverts the palette. Returns a pointer into wasm memory.
#[no_mangle]
pub extern "C" fn pfp_render(seed: u64, size: u32, hue: f64, eyes: u32, dark: u32) -> *mut u8 {
    let svg = verity_pfp::render_opts(seed, size, fill(hue), eyes != 0, dark != 0);
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = svg;
        o.as_mut_ptr()
    })
}

/// Length of the last rendered SVG in bytes.
#[no_mangle]
pub extern "C" fn pfp_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// Writable scratch buffer — for passing a name to
/// `pfp_name_seed`. Its size in bytes comes from
/// `pfp_scratch_len`; names longer than that are truncated.
#[no_mangle]
pub extern "C" fn pfp_scratch() -> *mut u8 {
    std::ptr::addr_of_mut!(SCRATCH).cast()
}

/// Size of the `pfp_scratch` buffer in bytes.
#[no_mangle]
pub extern "C" fn pfp_scratch_len() -> usize {
    SCRATCH_MAX
}

/// `name_seed` — FNV-1a of the name bytes at `s[..n]`, the same
/// face the bot gets.
#[no_mangle]
pub extern "C" fn pfp_name_seed(s: *const u8, n: usize) -> u64 {
    let bytes = unsafe { std::slice::from_raw_parts(s, n.min(SCRATCH_MAX)) };
    verity_pfp::name_seed(bytes)
}
