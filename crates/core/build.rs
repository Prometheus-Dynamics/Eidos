fn main() {
    println!("cargo:rustc-check-cfg=cfg(eidos_riscv_f)");
    println!("cargo:rustc-check-cfg=cfg(eidos_riscv_d)");
    println!("cargo:rerun-if-env-changed=TARGET");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");

    let target = std::env::var("TARGET").unwrap_or_default();
    let rustflags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();

    // Detect RISC-V F/D hardware extensions from the target triple's ISA prefix
    // (e.g. `riscv32imafc-*`, `riscv64gc-*`) because rustc does not expose
    // `target_feature = "f"` / `"d"` in stable `#[cfg(...)]` predicates.
    let isa = target
        .strip_prefix("riscv32")
        .or_else(|| target.strip_prefix("riscv64"))
        .and_then(|rest| rest.split('-').next());

    if let Some(isa) = isa {
        // Only examine base single-letter extensions before any `z*` / `_` multi-letter suffix.
        let base_ext = isa.split(['_', 'z', 's', 'x']).next().unwrap_or("");
        let disables_f = rustflags.contains("-f");
        let disables_d = rustflags.contains("-d");
        let has_f = (base_ext.contains('f') || base_ext.contains('g')) && !disables_f;
        let has_d = (base_ext.contains('d') || base_ext.contains('g')) && !disables_d;
        if has_f {
            println!("cargo:rustc-cfg=eidos_riscv_f");
        }
        if has_d {
            println!("cargo:rustc-cfg=eidos_riscv_d");
        }
    }
}
