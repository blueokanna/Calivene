pub mod api;
mod calivene_generated;

/// Retain this package's bridge exports when linked into another native library.
// TODO: Improve this if a secondary rlib package is needed in production.
pub fn link_bridge() {
    std::hint::black_box([
        calivene_generated::calivene_get_rust_content_hash as *const (),
        calivene_generated::calivene_pde_ffi_dispatcher_primary as *const (),
        calivene_generated::calivene_pde_ffi_dispatcher_sync as *const (),
        calivene_generated::calivene_dart_fn_deliver_output as *const (),
    ]);
}
