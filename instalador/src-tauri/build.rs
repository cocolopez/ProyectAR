fn main() {
    // La versión sale de la app, así no hay que cambiarla en dos lados.
    let conf = "../../src-tauri/tauri.conf.json";
    println!("cargo:rerun-if-changed={conf}");
    println!("cargo:rerun-if-changed=payload/setup.exe");
    let txt = std::fs::read_to_string(conf).expect("no encuentro la config de la app");
    let v = txt
        .split("\"version\"")
        .nth(1)
        .and_then(|s| s.split('"').nth(1))
        .expect("falta \"version\" en tauri.conf.json");
    println!("cargo:rustc-env=APP_VERSION={v}");
    tauri_build::build()
}
