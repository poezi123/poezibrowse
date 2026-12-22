fn main() {
    // The linker flags only depend on this script and the Cargo feature set.
    // Avoid walking makepkg's restricted staging directory for every build.
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_CEF").is_some() {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib/poezibrowse");
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/cef");
        println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
    }
}
