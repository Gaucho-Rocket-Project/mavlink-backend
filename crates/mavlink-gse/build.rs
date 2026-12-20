//! Generates Rust bindings for custom MAVLink dialects.

use mavlink_bindgen::XmlDefinitions;
use std::{env, path::PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let definitions_dir = manifest_dir.join("dialects");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let bindings = mavlink_bindgen::generate(XmlDefinitions::Directory(definitions_dir), out_dir)
        .expect("Failed to generate MAVLink bindings");

    mavlink_bindgen::emit_cargo_build_messages(&bindings);

    println!("cargo:rerun-if-changed=dialects");
}
