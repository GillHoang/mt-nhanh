fn main() {
    let d = std::env::var("CARGO_MANIFEST_DIR").unwrap(); println!("cargo:rerun-if-changed=cuaso.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED"); println!("cargo:rerun-if-changed=khuon/app.res"); println!("cargo:rustc-link-arg-bins={d}\\khuon\\app.res"); println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{d}\\cuaso.manifest");
}
