use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let src = manifest_dir.join("generated_tmpl");

    let generated = out_dir.join("generated_crate");
    let manifest = generated.join("Cargo.toml");
    copy_dir_all(&src, &generated).expect("failed to copy generated_tmpl into OUT_DIR");

    
    // Instead of copy - crate can be modified there

    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let build_status = Command::new(&cargo)
        .arg("build")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("-vv")
        .status()
        .expect("failed to invoke cargo build");

    assert!(
        build_status.success(),
        "cargo build failed for generated crate"
    );

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", src.display());
}
