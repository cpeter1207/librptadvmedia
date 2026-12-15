//! Bind the released file and speech headers and our own descriptor together.
use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=RPTADV_INCLUDE_DIR");
    let include = env::var("RPTADV_INCLUDE_DIR").unwrap_or_else(|_| "/usr/include".into());
    bindgen::Builder::default()
        .header("include/rptadvmedia/rptadvmedia.h")
        .clang_arg(format!("-I{include}"))
        .allowlist_type("rptadv_.*")
        .allowlist_var("RPTADV_.*")
        .allowlist_function("rptadv_(file|speech)_adapter_descriptor")
        .prepend_enum_name(false)
        .generate_comments(false)
        .layout_tests(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bind the media preparation and installed provider headers")
        .write_to_file(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("abi.rs"))
        .unwrap();
}
