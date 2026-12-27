fn main() {
    let commands = tauri_build::AppManifest::new().commands(&["options", "finish"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).unwrap();
}
