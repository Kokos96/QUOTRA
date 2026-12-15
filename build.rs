use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/resources.rc");
    println!("cargo:rerun-if-changed=assets/quotra.manifest");
    println!("cargo:rerun-if-changed=logo/black/QUOTRA.ico");

    let target = env::var("TARGET").unwrap_or_default();
    if target.contains("windows") {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let res_obj = out_dir.join("resources.o");

        let windres = if target.contains("gnu") {
            "x86_64-w64-mingw32-windres"
        } else {
            "windres"
        };

        let status = Command::new(windres)
            .args([
                "assets/resources.rc",
                "-O",
                "coff",
                "-o",
                res_obj.to_str().unwrap(),
            ])
            .status();

        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={}", res_obj.display());
            } else {
                println!("cargo:warning=windres exited with non-zero status");
            }
        }
    }
}
