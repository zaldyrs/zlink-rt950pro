use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    for (bin, script) in [("zlink-arm-link-smoke", "synthetic-link.x"), ("zlink-reference-layout", "reference-layout.x")] {
        println!("cargo:rustc-link-arg-bin={bin}=-T{}", root.join(script).display());
        println!("cargo:rerun-if-changed={script}");
    }
}
