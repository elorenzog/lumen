fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=lumen.rc");
    println!("cargo:rerun-if-changed=../../src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!("VERSION_NUM={},0", version.replace('.', ","));
    let label = format!(r#"VERSION_TEXT="{version}""#);
    embed_resource::compile("lumen.rc", &[numbers.as_str(), label.as_str()])
        .manifest_required()
        .expect("No se pudieron integrar los recursos de Lumen");
}
