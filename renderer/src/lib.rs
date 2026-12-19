//! WebAssembly drawing surfaces. The host writes one UTF-8 JSON request into
//! input(), then copies the returned pixels before invoking the module again.
#![cfg(target_arch = "wasm32")]
#![allow(dead_code)]
mod art;
mod canvas;
mod effects;
mod hud;
mod surface;
mod world;
use serde_json::Value;
use std::cell::RefCell;
use surface::Surface;

thread_local! {
    static REQUEST:RefCell<Vec<u8>>=const {RefCell::new(Vec::new())};
    static FIELD:RefCell<Surface>=RefCell::new(Surface::new(480,200));
    static HUD:RefCell<Surface>=RefCell::new(Surface::new(1520,630));
}

#[no_mangle]
pub extern "C" fn input(len: usize) -> *mut u8 {
    REQUEST.with_borrow_mut(|v| {
        v.resize(len, 0);
        v.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn paint(layer: u32) -> *const u8 {
    let Ok(v) = REQUEST.with_borrow(|v| serde_json::from_slice::<Value>(v)) else {
        return std::ptr::null();
    };
    match layer {
        0 | 1 => FIELD.with_borrow_mut(|s| {
            if layer == 0 {
                world::draw(s, &v)
            } else {
                world::preview(s, &v)
            }
            s.pixels.data().as_ptr()
        }),
        2 => HUD.with_borrow_mut(|s| {
            s.pixels.data_mut().fill(0);
            let mut overlay = hud::Hud(s, 1.);
            overlay.draw(&v);
            for row in v[4].as_array().into_iter().flatten() {
                let num = |i: usize| row[i].as_f64().unwrap_or_default();
                overlay.floating(
                    &row[0].as_str().unwrap_or("").to_uppercase(),
                    &[num(1), num(2), num(3), num(5)],
                    num(4) as u32,
                )
            }
            s.pixels.data().as_ptr()
        }),
        _ => std::ptr::null(),
    }
}

mod panel;

#[no_mangle]
pub extern "C" fn menu() -> usize {
    REQUEST.with_borrow_mut(|buf| {
        let Ok(data) = serde_json::from_slice(buf) else {
            return 0;
        };
        *buf = panel::screen(&data).into_bytes();
        buf.len()
    })
}

#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    REQUEST.with_borrow(|buf| buf.as_ptr())
}

mod timeline;

#[no_mangle]
pub extern "C" fn plan() -> usize {
    REQUEST.with_borrow_mut(|buf| {
        let Ok(data) = serde_json::from_slice(buf) else {
            return 0;
        };
        *buf = serde_json::to_vec(&timeline::plan(&data)).unwrap();
        buf.len()
    })
}
