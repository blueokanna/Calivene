#[cfg(feature = "codegen")]
#[path = "codegen/build.rs"]
mod codegen;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "codegen")]
    codegen::run();
}
