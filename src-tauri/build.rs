mod app_commands;
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let arch = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") {
            "arm64"
        } else {
            "x86_64"
        };
        let target = format!("{arch}-apple-macosx12.0");
        // MediaPlayer must see the identity and event loop of the signed player.
        for name in ["CuradoMedia"] {
            let object = out.join(format!("{name}.o"));
            let status = std::process::Command::new("xcrun")
                .args([
                    "clang",
                    "-target",
                    &target,
                    "-fobjc-arc",
                    "-fblocks",
                    "-O2",
                    "-c",
                    &format!("native/{name}.m"),
                    "-o",
                ])
                .arg(&object)
                .status()
                .expect("Xcode clang is required for media controls");
            assert!(status.success(), "macOS media controls compilation failed");
            println!("cargo:rerun-if-changed=native/{name}.m");
        }
        let status = std::process::Command::new("xcrun")
            .args(["libtool", "-static", "-o"])
            .arg(out.join("libcurado_media.a"))
            .arg(out.join("CuradoMedia.o"))
            .status()
            .expect("Xcode libtool is required");
        assert!(status.success(), "macOS media controls archive failed");
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=curado_media");
        println!("cargo:rustc-link-lib=framework=MediaPlayer");
        println!("cargo:rustc-link-lib=framework=Foundation");
        let status = std::process::Command::new("xcrun")
            .args([
                "swiftc",
                "-O",
                "-framework",
                "AppKit",
                "-framework",
                "MetalKit",
                "native/CuradoVisuals.swift",
                "-o",
            ])
            .arg(out.join("curado-visuals"))
            .arg("-module-cache-path")
            .arg(out.join("swift-module-cache"))
            .args(["-target", &target])
            .status()
            .expect("Xcode Swift compiler is required for Metal visuals");
        assert!(status.success(), "Metal visualizer compilation failed");
        println!("cargo:rerun-if-changed=native/CuradoVisuals.swift");
        let status = std::process::Command::new("xcrun")
            .args([
                "swiftc",
                "-O",
                "-framework",
                "AVFoundation",
                "-framework",
                "Vision",
                "-framework",
                "CoreImage",
                "native/CuradoTracker.swift",
                "-o",
            ])
            .arg(out.join("curado-tracker"))
            .arg("-module-cache-path")
            .arg(out.join("swift-module-cache"))
            .args(["-target", &target])
            .status()
            .expect("Xcode Swift compiler is required for camera tracking");
        assert!(status.success(), "Camera tracker compilation failed");
        println!("cargo:rerun-if-changed=native/CuradoTracker.swift");
    }
    println!("cargo:rerun-if-changed=app_commands.rs");
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(app_commands::COMMANDS)),
    )
    .expect("Application command permissions must compile");

    // tauri-winres links resource.lib only to binaries. The library test
    // executable also imports TaskDialogIndirect and needs Common Controls 6.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!(
            "cargo:rustc-link-search=native={}",
            std::env::var("OUT_DIR").unwrap()
        );
    }
}
