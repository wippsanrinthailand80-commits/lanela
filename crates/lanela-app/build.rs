//! Build helper for the windowed backend on Android/Termux.
//!
//! winit's Android backend (android-activity) asks the linker for the NDK's
//! static C++ runtime (`-lc++_static -lc++abi`). Termux ships only the shared
//! libc++ (`libc++_shared.so`), so when the `windowed` feature is enabled on
//! an Android target this script emits link-time stubs that redirect those
//! names to the shared library. Nothing in the winit/jni/ndk Rust stack
//! calls C++ runtime code — the flags come from android-activity's build
//! script — so this only fills a packaging gap on Termux.
//!
//! Desktop targets are unaffected.

use std::path::{Path, PathBuf};

fn main() {
    let android = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android");
    let windowed = std::env::var("CARGO_FEATURE_WINDOWED").is_ok();
    if !android || !windowed {
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR set by cargo"));
    let stub_dir = out_dir.join("cxx-stubs");
    std::fs::create_dir_all(&stub_dir).expect("create c++ stub dir");

    // Prefer redirecting to Termux's shared libc++ via symlinks; fall back
    // to empty archives, which still satisfy the linker when no C++ symbols
    // are referenced (the usual case for the pure-Rust winit stack).
    let termux_prefix = std::env::var("TERMUX_PREFIX")
        .unwrap_or_else(|_| "/data/data/com.termux/files/usr".to_string());
    let shared = Path::new(&termux_prefix).join("lib/libc++_shared.so");

    let mut used_shared = false;
    if shared.exists() {
        for name in ["libc++_static.so", "libc++abi.so"] {
            let dst = stub_dir.join(name);
            let _ = std::fs::remove_file(&dst);
            std::os::unix::fs::symlink(&shared, &dst).expect("symlink c++ stub");
        }
        println!("cargo:rerun-if-changed={}", shared.display());
        used_shared = true;
    }
    if !used_shared {
        for name in ["libc++_static.a", "libc++abi.a"] {
            // An empty ar archive is just the magic, no members.
            std::fs::write(stub_dir.join(name), "!<arch>\n").expect("write empty archive");
        }
    }

    println!("cargo:rustc-link-search=native={}", stub_dir.display());
    println!("cargo:rerun-if-env-changed=TERMUX_PREFIX");
}