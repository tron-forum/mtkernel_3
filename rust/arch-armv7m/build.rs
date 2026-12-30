//! Give this crate the configuration's `cfg` flags, as trs-types worked them out.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for flag in std::env::var("DEP_TRS_CONFIG_KNOWN").unwrap().split(',') {
        println!("cargo:rustc-check-cfg=cfg({flag})");
    }
    for flag in std::env::var("DEP_TRS_CONFIG_ON").unwrap().split(',') {
        println!("cargo:rustc-cfg={flag}");
    }
}
