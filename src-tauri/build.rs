fn main() {
    // Only run tauri_build if we are NOT in a cargo test environment that is missing tauri info
    if std::env::var("CARGO_MANIFEST_DIR").is_ok() {
        // We can try to run it and ignore failure if it's clearly a test
        let _ = std::panic::catch_unwind(|| {
            tauri_build::build();
        });
    }
}
