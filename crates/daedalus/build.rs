//! Exports this crate's enabled features for `daedalus::crate_build_info!`
//! (`#[plugin(.., crate_build)]` on `EidosNodes`), so a plugin library built
//! with other features than its host is named with the exact difference.

fn main() {
    let features = std::env::var("CARGO_CFG_FEATURE").unwrap_or_default();
    println!("cargo:rustc-env=DAEDALUS_CRATE_FEATURES={features}");
    println!("cargo:rerun-if-changed=build.rs");
}
