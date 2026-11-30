use wasm_bindgen::prelude::*;

pub mod api;
pub mod dom;
pub mod landing;
pub mod store;

#[wasm_bindgen]
pub fn boot_landing() {
    landing::boot();
}

#[wasm_bindgen]
pub fn boot_store() {
    store::boot();
}
