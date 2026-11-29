use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[link(name = "pakem")]
extern "C" {
    fn rust_invoke(slot: *const c_char, payload: *const c_char) -> *const c_char;
}

/// Jembatan ringan FFI Batik -> Pakem Core
/// Mengelola marshalling pointer C-ABI dengan aman dan cepat
#[no_mangle]
pub extern "C" fn batik_bridge_invoke(slot: *const c_char, payload: *const c_char) -> *const c_char {
    if slot.is_null() {
        return CString::new("{\"ok\":false,\"error\":\"null_slot\"}").unwrap().into_raw();
    }
    
    // Delegasikan langsung ke Pakem-RS Core Engine (libpakem.so)
    unsafe { rust_invoke(slot, payload) }
}
