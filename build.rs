#[cfg(feature = "codegen")]
#[path = "frb_codegen/build.rs"]
mod codegen;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "codegen")]
    codegen::run();
}
