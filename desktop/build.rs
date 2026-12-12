// free signals: https://194-242-56-10.sslip.io/m/gh
fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["close_completed_window", "startup_action", "frame_ready"])),
    )
    .expect("desktop configuration must be valid");
}
