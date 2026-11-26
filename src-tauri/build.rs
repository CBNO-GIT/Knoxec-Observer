fn main() {
    // macOS: CoreAudio zwak koppelen. Systeemgeluid opnemen (Core Audio taps) bestaat pas sinds macOS 14.2;
    // zo start de app ook op oudere Macs, waar Observer die functie niet aanbiedt.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,CoreAudio");
    }
    tauri_build::build()
}
