use std::env;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let upstream = manifest_dir.join("dxil-spirv");

    if !upstream.join("CMakeLists.txt").exists() {
        panic!(
            "dxil-spirv submodule is not initialized at `{}`.\n\
             Run: git submodule update --init --recursive",
            upstream.display()
        );
    }

    let dst = build_with_cmake(&upstream);
    link_static(&dst);
    generate_bindings(&upstream, &manifest_dir);

    println!("cargo:rerun-if-changed=build.rs");
}

fn build_with_cmake(upstream: &Path) -> PathBuf {
    let mut cfg = cmake::Config::new(upstream);

    let profile = env::var("PROFILE").unwrap_or_else(|_| "release".to_string());
    let build_type = if profile == "debug" {
        "Debug"
    } else {
        "Release"
    };

    cfg.define("DXIL_SPIRV_CLI", "OFF")
        .define("DXIL_SPIRV_NATIVE_LLVM", "OFF")
        .define("CMAKE_BUILD_TYPE", build_type)
        .define(
            "CMAKE_MSVC_RUNTIME_LIBRARY",
            "MultiThreaded$<$<CONFIG:Debug>:Debug>DLL",
        )
        .profile(build_type)
        .build_target("dxil-spirv-c-static");

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        cfg.cxxflag("/EHsc");
    }

    cfg.build()
}

fn link_static(dst: &Path) {
    let build_dir = dst.join("build");

    for search_dir in [&build_dir, dst] {
        println!("cargo:rustc-link-search=native={}", search_dir.display());

        for config in ["Release", "Debug", "RelWithDebInfo"] {
            println!(
                "cargo:rustc-link-search=native={}",
                search_dir.join(config).display()
            );
        }
    }

    register_lib_dirs(&build_dir);

    for lib in [
        "dxil-spirv-c-static",
        "dxil-converter",
        "spirv-module",
        "dxil-utils",
        "dxil-debug",
        "dxbc-spirv",
        "glslang-spirv-builder",
        "llvm-bc",
        "bc-decoder",
    ] {
        println!("cargo:rustc-link-lib=static={lib}");
    }

    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => println!("cargo:rustc-link-lib=dylib=c++"),

        Ok(os) if os != "windows" => println!("cargo:rustc-link-lib=dylib=stdc++"),
        _ => {}
    }
}

fn register_lib_dirs(dir: &Path) {
    if !dir.is_dir() {
        return;
    }
    let mut has_lib = false;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                register_lib_dirs(&path);
            } else if path.extension().is_some_and(|e| e == "lib" || e == "a") {
                has_lib = true;
            }
        }
    }
    if has_lib {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
}

fn generate_bindings(upstream: &Path, manifest_dir: &Path) {
    let header = upstream.join("dxil_spirv_c.h");
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());

    let mut builder = bindgen::Builder::default()
        .header(header.display().to_string())
        .clang_arg(format!("-I{}", upstream.display()))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("dxil_spv_.*")
        .allowlist_type("dxil_spv_.*")
        .allowlist_var("DXIL_SPV_.*")
        .derive_debug(true)
        .derive_default(true);

    builder = builder
        .clang_arg("-DDXIL_SPV_ENABLE_EXPERIMENTAL_WORKGRAPHS")
        .clang_arg("-DDXIL_SPV_ENABLE_EXPERIMENTAL_MULTIVIEW");

    let bindings = builder
        .generate()
        .expect("bindgen failed on dxil_spirv_c.h");

    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("failed to write bindings.rs");

    let manifest = manifest_dir.to_string_lossy();
    let in_target_package = manifest.contains(&format!(
        "{}package{}",
        std::path::MAIN_SEPARATOR,
        std::path::MAIN_SEPARATOR
    ));
    if !in_target_package {
        let _ = std::fs::create_dir_all(manifest_dir.join("generated"));
        let _ = bindings.write_to_file(manifest_dir.join("generated").join("bindings.rs"));
    }
}
