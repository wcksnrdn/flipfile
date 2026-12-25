fn main() {
    // macOS: the Apple Intelligence helper behind AI summaries (intelligence/main.swift),
    // bundled next to the app binary as `externalBin` (tauri.macos.conf.json), so it has
    // to exist before tauri-build looks for it.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        build_intelligence_helper();
        link_compiler_runtime();
    }

    // Declaring the app's own commands makes them subject to capabilities like plugin
    // commands: without this, every #[tauri::command] would be callable from any window.
    // Each one is then allowed explicitly in capabilities/*.json (`allow-<name>`).
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "convert_batch",
            "cancel_conversion",
            "compress_estimate",
            "editor_open",
            "editor_save",
            "editor_close",
            "pages_open",
            "pages_save",
            "read_clipboard",
            "option_key_down",
            "settings_summary",
            "store_install",
            "set_glass",
            "set_workshop_window",
            "quit_app",
            "summary_status",
            "summary_warm",
            "summarize",
            "summary_run",
            "summary_redo",
            "summary_ask",
            "summary_show",
            "summary_close",
            "summary_copy",
            "summary_save",
            "summary_settings",
            "toast_show",
            "toast_current",
            "toast_fit",
            "toast_close",
            "ui_size_get",
            "ui_size_set",
            "translate_models",
            "translate_download",
            "translate_stop",
            "translate_remove",
            "translate_choose",
        ]),
    ))
    .expect("failed to run tauri-build");
}

/// whisper.cpp's Metal code checks the macOS version at run time (`@available`), which
/// calls `__isPlatformVersionAtLeast` from clang's runtime library. Rust links without
/// it (`-nodefaultlibs`), and Xcode's clang doesn't add it then: without this, linking
/// for an older macOS than the SDK's fails with an undefined symbol. A static library
/// only gives what is still missing, so this changes nothing where it is already there.
fn link_compiler_runtime() {
    use std::process::Command;
    let dir = Command::new("xcrun")
        .args(["--sdk", "macosx", "clang", "--print-resource-dir"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()).join("lib/darwin"));
    match dir {
        Some(dir) if dir.join("libclang_rt.osx.a").is_file() => {
            println!("cargo:rustc-link-search=native={}", dir.display());
            println!("cargo:rustc-link-lib=static=clang_rt.osx");
        }
        _ => println!("cargo:warning=clang's runtime library (libclang_rt.osx.a) was not found; linking may fail"),
    }
}

/// Compiles flipfile-ai with the Swift compiler of the Xcode (Command Line) Tools. It
/// needs the macOS 26 SDK (FoundationModels); with an older one, a stand-in that reports
/// summaries as unavailable is bundled instead, so the app still builds and runs. Release
/// builds set FLIPFILE_REQUIRE_AI, so they fail instead of quietly shipping without it.
fn build_intelligence_helper() {
    use std::path::Path;
    use std::process::Command;

    let source = Path::new("intelligence/main.swift");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-env-changed=FLIPFILE_REQUIRE_AI");
    let target = std::env::var("TARGET").expect("TARGET is set by cargo");
    let arch = if target.starts_with("aarch64") { "arm64" } else { "x86_64" };
    let output = Path::new("binaries").join(format!("flipfile-ai-{target}"));
    std::fs::create_dir_all("binaries").expect("failed to create src-tauri/binaries");

    // Up to date: tauri-build reruns this script for many reasons, Swift takes seconds
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(built), Some(changed)) = (modified(&output), modified(source))
        && built >= changed
        && std::fs::read(&output).is_ok_and(|bytes| !bytes.starts_with(b"#!"))
    {
        return;
    }

    let compiled = Command::new("xcrun")
        .args(["--sdk", "macosx", "swiftc", "-O", "-parse-as-library"])
        .args(["-target", &format!("{arch}-apple-macos26.0")])
        .arg("-o")
        .arg(&output)
        .arg(source)
        .output();
    if !matches!(&compiled, Ok(out) if out.status.success()) {
        // The compiler's first error says why (cargo hides a build script's own output)
        let reason = match &compiled {
            Ok(out) => String::from_utf8_lossy(&out.stderr).lines().find(|l| l.contains("error")).unwrap_or("").trim().to_string(),
            Err(e) => e.to_string(),
        };
        if std::env::var_os("FLIPFILE_REQUIRE_AI").is_some() {
            panic!("flipfile-ai could not be compiled, and FLIPFILE_REQUIRE_AI is set: {reason}");
        }
        println!("cargo:warning=flipfile-ai could not be compiled (Xcode with the macOS 26 SDK is needed); AI summaries will be unavailable in this build");
        println!("cargo:warning=flipfile-ai: {reason}");
        std::fs::write(&output, "#!/bin/sh\necho '{\"event\":\"status\",\"available\":false,\"reason\":\"unsupported\"}'\n")
            .expect("failed to write the flipfile-ai stand-in");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&output, std::fs::Permissions::from_mode(0o755));
        }
    }
}
