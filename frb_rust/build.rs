fn main() {
    if std::env::var("CARGO_CFG_TARGET_FAMILY")
        .is_ok_and(|families| families.split(',').any(|family| family == "wasm"))
    {
        println!("cargo:rustc-cfg=wasm");
    }
}
