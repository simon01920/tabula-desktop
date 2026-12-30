use std::env::var;

fn main() {
    println!("cargo:rerun-if-env-changed=PIPER_LIB_DIR");
    if var("CARGO_FEATURE_PIPER").is_ok() {
        let dir = var("PIPER_LIB_DIR").expect("PIPER_LIB_DIR is not set: run scripts/setup.sh");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=dylib=piper");
    }
    match var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => println!("cargo:rustc-link-arg-bins=-Wl,-rpath,@loader_path"),
        // libpiper reads paths in the code page of the process: without this manifest a folder
        // name outside that code page ends the program with a C++ exception
        Ok("windows") => {
            let manifest = format!("{}/utf8.manifest", var("CARGO_MANIFEST_DIR").unwrap());
            println!("cargo:rerun-if-changed={manifest}");
            println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
            println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{manifest}");
        }
        _ => {}
    }
}
