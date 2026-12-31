//! Windows: embute assets/icon/icon.ico no .exe (windres do MinGW, o mesmo que linka o jogo).
fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/icon.ico");
    let env = |k| std::env::var(k).unwrap_or_default();
    if env("CARGO_CFG_TARGET_OS") != "windows" { return }
    // exporta os símbolos de GPU dedicada (main.rs)
    println!("cargo:rerun-if-changed=gpu.def");
    println!("cargo:rustc-link-arg-bins={}/gpu.def", env("CARGO_MANIFEST_DIR"));
    let (out, arch) = (env("OUT_DIR"), env("CARGO_CFG_TARGET_ARCH"));
    let ico = format!("{}/../../assets/icon/icon.ico", env("CARGO_MANIFEST_DIR")).replace('\\', "/");
    let (rc, obj) = (format!("{out}/icon.rc"), format!("{out}/icon.o"));
    std::fs::write(&rc, format!("1 ICON \"{ico}\"\n")).unwrap();
    let windres = format!("{}-w64-mingw32-windres", if arch == "x86" { "i686" } else { &arch });
    match std::process::Command::new(&windres).args([&rc, "-O", "coff", "-o", &obj]).status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={obj}"),
        _ => println!("cargo:warning={windres} falhou: .exe sem ícone"),
    }
}
