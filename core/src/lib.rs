pub mod actions;
pub mod advance;
mod arena;
pub mod build;
pub(crate) mod drops;
pub mod farm;
pub mod host;
pub mod party;
pub mod items;
pub mod mobile;
mod mobile_sync;
pub mod progress;
pub mod pyjson;
pub mod random;
mod skills;
pub mod store;
pub mod view;
pub use arena::{Battle, ResultLog};
use std::ffi::{c_char, CStr, CString};

fn process<T: serde::de::DeserializeOwned, U: serde::Serialize>(
    input: &CStr,
    run: impl FnOnce(T) -> Option<U> + std::panic::UnwindSafe,
) -> *mut c_char {
    std::panic::catch_unwind(|| {
        let state = serde_json::from_slice(input.to_bytes()).ok()?;
        let output = serde_json::to_vec(&run(state)?).ok()?;
        Some(CString::new(output).ok()?.into_raw())
    })
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// Input must be a valid NUL-terminated UTF-8 snapshot. Release non-null
/// results exactly once with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_fight(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, |battle: Battle| {
        battle.run()
    })
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 Build. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_unit(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, |build: build::Build| {
        build.resolve()
    })
}

/// # Safety
/// Pointer must be a live string result from this library.
#[no_mangle]
pub unsafe extern "C" fn afk_free(output: *mut c_char) {
    if !output.is_null() {
        drop(unsafe { CString::from_raw(output) });
    }
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 Forecast. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_rates(input: *const c_char, stage: i64) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, |mut f: farm::Forecast| {
        f.rates(stage)
    })
}

/// Release non-null results exactly once with afk_free.
#[no_mangle]
pub extern "C" fn afk_milestone(breaks: i64, reborn: i64) -> *mut c_char {
    if !(0..=1000000).contains(&breaks) || !(0..=4).contains(&reborn) {
        return std::ptr::null_mut();
    }
    progress::milestone(breaks, reborn)
        .and_then(|v| serde_json::to_vec(&v).ok())
        .and_then(|bytes| CString::new(bytes).ok())
        .map_or(std::ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 Allocation. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_auto(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, skills::Allocation::auto)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 Segment. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_advance(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, advance::Segment::run)
}


/// # Safety
/// Input must be a NUL-terminated UTF-8 action Request. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_action(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, actions::Request::run)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 StoreRequest. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_store(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, store::StoreRequest::run)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 mobile::Input. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_mobile(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, mobile::Input::run)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 advance::Full. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_advance_full(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, advance::Full::run)
}

/// # Safety
/// Input must be a NUL-terminated UTF-8 view::ViewRequest. Release results with afk_free.
#[no_mangle]
pub unsafe extern "C" fn afk_view(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    process(unsafe { CStr::from_ptr(input) }, view::ViewRequest::run)
}

/// Room for an input string, for hosts that cannot pass their own memory (WASM).
/// Write the bytes and a NUL, call, then release with afk_dealloc(ptr, len).
#[no_mangle]
pub extern "C" fn afk_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// ptr and len must come from one afk_alloc call.
#[no_mangle]
pub unsafe extern "C" fn afk_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
    }
}

/// Length of a result string, so a WASM host can read it without scanning.
///
/// # Safety
/// output must be a live result of this library.
#[no_mangle]
pub unsafe extern "C" fn afk_len(output: *const c_char) -> usize {
    if output.is_null() { 0 } else { unsafe { CStr::from_ptr(output) }.to_bytes().len() }
}
