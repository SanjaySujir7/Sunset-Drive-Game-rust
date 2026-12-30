mod music;

fn main() {
    println!("cargo:rerun-if-changed=music.rs");
    println!("cargo:rerun-if-changed=build.rs");
    music::render();
    // Some Linux desktops ship the ALSA runtime without its linker symlink.
    #[cfg(target_os = "linux")]
    if std::env::var("HOST") == std::env::var("TARGET") {
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let link = out.join("libasound.so");
        if let Ok(output) = std::process::Command::new("cc")
            .arg("-print-file-name=libasound.so.2")
            .output()
        {
            let path = String::from_utf8_lossy(&output.stdout);
            if std::path::Path::new(path.trim()).is_file() {
                if !link.exists() {
                    std::os::unix::fs::symlink(path.trim(), link).unwrap();
                }
                println!("cargo:rustc-link-search=native={}", out.display());
            }
        }
    }
}
