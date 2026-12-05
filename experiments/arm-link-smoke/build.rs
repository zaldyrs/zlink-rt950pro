use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=ZLINK_LOCAL_CAL_CRC");
    if let Ok(s)=std::env::var("ZLINK_LOCAL_CAL_CRC") {
        assert!(s.len()==8 && s.bytes().all(|b| b.is_ascii_hexdigit()),
                "local calibration fingerprint must be exactly eight hexadecimal characters");
    }
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    for (bin, script) in [("zlink-arm-link-smoke", "synthetic-link.x"), ("zlink-reference-layout", "reference-layout.x")] {
        println!("cargo:rustc-link-arg-bin={bin}=-T{}", root.join(script).display());
        println!("cargo:rerun-if-changed={script}");
    }
}
