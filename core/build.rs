fn main() {
    // The DLL exports are only used by WebAssembly. MinGW otherwise attempts
    // to export every debug symbol and can exceed the PE ordinal limit.
    if std::env::var("TARGET").unwrap().ends_with("windows-gnu") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,--exclude-all-symbols");
    }
}
