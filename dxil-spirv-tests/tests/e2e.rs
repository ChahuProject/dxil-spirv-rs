mod harness;

use harness::{TestStatus, discover_tested_shaders, discover_upstream_shaders, test_shader};

#[test]
fn __child_noop__() {
    if harness::run_single_shader_child() {
        std::process::exit(0);
    }
}

#[test]
fn test_completeness_check() {
    let upstream = discover_upstream_shaders();
    let tested = discover_tested_shaders();

    assert!(
        !upstream.is_empty(),
        "upstream shader set is empty — is the submodule initialized?\n\
         Run: git submodule update --init --recursive"
    );
    assert!(
        !tested.is_empty(),
        "test shader set is empty — did build.rs sync fail?\n\
         Check build output for sync errors."
    );

    let missing: Vec<_> = upstream.difference(&tested).collect();
    let extra: Vec<_> = tested.difference(&upstream).collect();

    if !missing.is_empty() {
        panic!(
            "Missing tests for {} upstream shaders:\n{}",
            missing.len(),
            missing
                .iter()
                .map(|s| format!("  - {}", s))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    if !extra.is_empty() {
        panic!(
            "Extra tests not in upstream ({}):\n{}",
            extra.len(),
            extra
                .iter()
                .map(|s| format!("  - {}", s))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    println!(
        "Completeness check passed: {} shaders covered",
        upstream.len()
    );
}

#[test]
fn test_smoke() {
    if cfg!(dxc_unavailable) {
        eprintln!("skipping smoke test: DXC is not runnable on this host");
        return;
    }

    let smoke_shaders = [
        "stages/simple.invariant.vert",
        "stages/boolean-io.vert",
        "stages/vertex-array-input.vert",
    ];

    for shader in smoke_shaders {
        let result = test_shader(shader);
        assert!(
            result.status == TestStatus::Pass,
            "Smoke test failed for {}: {:?}",
            shader,
            result.error
        );
        println!(
            "PASS: {} ({} SPIR-V words)",
            shader,
            result.spirv_len.unwrap()
        );
    }
}

#[test]
fn test_dxbc_detection() {
    let mut dxbc_minimal = Vec::new();
    dxbc_minimal.extend_from_slice(b"DXBC");
    dxbc_minimal.extend_from_slice(&[0u8; 16]);
    dxbc_minimal.extend_from_slice(&32u32.to_le_bytes());
    dxbc_minimal.extend_from_slice(&0u32.to_le_bytes());

    match dxil_spirv::ParsedBlob::parse(&dxbc_minimal) {
        Ok(_) => {
            println!("DXBC minimal parsed unexpectedly but without crash");
        }
        Err(e) => {
            println!("DXBC minimal correctly rejected: {}", e);
        }
    }

    let not_dxbc = b"NOT_DXBC_AT_ALL";
    if dxil_spirv::ParsedBlob::parse(not_dxbc).is_ok() {
        panic!("non-DXBC buffer should not parse successfully");
    }
}

#[test]
fn test_stages() {
    run_category("stages");
}

#[test]
fn test_resources() {
    run_category("resources");
}

#[test]
fn test_asm() {
    run_category("asm");
}

macro_rules! category_tests {
    ($($name:ident => $dir:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                run_category($dir);
            }
        )*
    };
}

category_tests! {
    test_ags => "ags",
    test_alloca_opts => "alloca-opts",
    test_auto_barrier => "auto-barrier",
    test_control_flow => "control-flow",
    test_descriptor_qa => "descriptor_qa",
    test_dxil_builtin => "dxil-builtin",
    test_fp16 => "fp16",
    test_heap_robustness => "heap-robustness",
    test_instrumentation => "instrumentation",
    test_llvm_builtin => "llvm-builtin",
    test_memory_model => "memory-model",
    test_nvapi => "nvapi",
    test_opts => "opts",
    test_raw_access => "raw-access",
    test_rov => "rov",
    test_sampler_feedback => "sampler-feedback",
    test_semantics => "semantics",
    test_vectorization => "vectorization",
    test_view_instancing => "view-instancing",
    test_vkmm => "vkmm",
}

fn run_category(category: &str) {
    if cfg!(dxc_unavailable) {
        eprintln!("skipping category '{category}': DXC is not runnable on this host");
        return;
    }
    let tested = discover_tested_shaders();
    let mut passed = 0;
    let mut failed = 0;
    let mut known = 0;
    let mut skipped = 0;
    let mut unexpected_failures = Vec::new();

    for shader in tested {
        if !shader.starts_with(category) {
            continue;
        }

        let result = test_shader(&shader);
        match result.status {
            TestStatus::Pass => {
                passed += 1;
                println!("PASS: {}", shader);
            }
            TestStatus::Fail => {
                failed += 1;
                unexpected_failures.push((shader.clone(), result.error.clone()));
                println!("FAIL: {} — {:?}", shader, result.error);
            }
            TestStatus::KnownFailure => {
                known += 1;
                println!("KNOWN: {} — {:?}", shader, result.error);
            }
            TestStatus::Skip => {
                skipped += 1;
                println!("SKIP: {} — {:?}", shader, result.error);
            }
        }
    }

    println!(
        "\n{}: {} passed, {} failed, {} known-failure, {} skipped",
        category, passed, failed, known, skipped
    );

    if !unexpected_failures.is_empty() {
        panic!(
            "{} unexpected failures in category '{}'):\n{}",
            unexpected_failures.len(),
            category,
            unexpected_failures
                .iter()
                .map(|(s, e)| format!("  - {}: {:?}", s, e))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

#[test]
fn test_metrics_report() {
    if cfg!(dxc_unavailable) {
        eprintln!("skipping metrics report: DXC is not runnable on this host");
        return;
    }
    let tested = discover_tested_shaders();
    let mut results = Vec::new();

    for shader in &tested {
        let result = test_shader(shader);
        results.push(result);
    }

    let total = results.len();
    let passed = results
        .iter()
        .filter(|r| r.status == TestStatus::Pass)
        .count();
    let failed = results
        .iter()
        .filter(|r| r.status == TestStatus::Fail)
        .count();
    let known = results
        .iter()
        .filter(|r| r.status == TestStatus::KnownFailure)
        .count();
    let skipped = results
        .iter()
        .filter(|r| r.status == TestStatus::Skip)
        .count();

    println!("\n=== Test Metrics ===");
    println!("Total shaders: {}", total);
    println!(
        "Passed: {} ({:.1}%)",
        passed,
        100.0 * passed as f64 / total as f64
    );
    println!(
        "Failed: {} ({:.1}%)",
        failed,
        100.0 * failed as f64 / total as f64
    );
    println!(
        "Known failures: {} ({:.1}%)",
        known,
        100.0 * known as f64 / total as f64
    );
    println!(
        "Skipped: {} ({:.1}%)",
        skipped,
        100.0 * skipped as f64 / total as f64
    );

    if failed > 0 {
        let failures: Vec<_> = results
            .iter()
            .filter(|r| r.status == TestStatus::Fail)
            .map(|r| format!("  - {}: {:?}", r.path, r.error))
            .collect();
        panic!(
            "Unexpected failures detected ({}):\n{}",
            failed,
            failures.join("\n")
        );
    }
    assert!(
        skipped == 0,
        "Skipped shaders detected (missing DXIL?): {}",
        skipped
    );

    let known_rate = known as f64 / total as f64;
    if known_rate > 0.20 {
        println!(
            "cargo:warning=Known failure rate is {:.1}% (>20%), consider improving remapper support",
            known_rate * 100.0
        );
    }

    check_regression_baseline(&results);
}

fn check_regression_baseline(results: &[harness::ShaderTestResult]) {
    use std::collections::HashMap;

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = std::path::Path::new(manifest_dir).parent().unwrap();
    let baseline_path = workspace_root.join("tests/regression_baseline.json");

    let current: HashMap<String, String> = results
        .iter()
        .map(|r| {
            let status = match r.status {
                TestStatus::Pass => "pass",
                TestStatus::Fail => "fail",
                TestStatus::KnownFailure => "known",
                TestStatus::Skip => "skip",
            };
            (r.path.clone(), status.to_string())
        })
        .collect();

    if std::env::var("DXIL_SPIRV_UPDATE_BASELINE").is_ok() {
        let json = serde_json::to_string_pretty(&current).expect("serialize baseline");
        std::fs::write(&baseline_path, json).expect("write baseline");
        println!("Regression baseline updated: {}", baseline_path.display());
        return;
    }

    if !baseline_path.exists() {
        println!(
            "No regression baseline found. Run with DXIL_SPIRV_UPDATE_BASELINE=1 to create one."
        );
        return;
    }

    let baseline_json = std::fs::read_to_string(&baseline_path).expect("read baseline");
    let baseline: HashMap<String, String> =
        serde_json::from_str(&baseline_json).expect("parse baseline");

    let mut regressions = Vec::new();
    let mut fixes = Vec::new();
    let mut new_shaders = Vec::new();

    for (path, current_status) in &current {
        match baseline.get(path) {
            Some(baseline_status) => {
                if baseline_status == "pass" && current_status != "pass" {
                    regressions.push(format!("  - {}: was pass, now {}", path, current_status));
                } else if baseline_status != "pass" && current_status == "pass" {
                    fixes.push(format!("  - {}: was {}, now pass", path, baseline_status));
                }
            }
            None => {
                new_shaders.push(format!(
                    "  - {}: new shader, status={}",
                    path, current_status
                ));
            }
        }
    }

    if !regressions.is_empty() {
        panic!(
            "REGRESSIONS DETECTED ({} shaders went from pass to non-pass):\n{}\n\
             Run with DXIL_SPIRV_UPDATE_BASELINE=1 to accept the new state.",
            regressions.len(),
            regressions.join("\n")
        );
    }

    if !fixes.is_empty() {
        println!("Fixed shaders ({}):", fixes.len());
        for f in &fixes {
            println!("{}", f);
        }
        println!("Consider updating the baseline with DXIL_SPIRV_UPDATE_BASELINE=1");
    }

    if !new_shaders.is_empty() {
        println!("New shaders ({}):", new_shaders.len());
        for n in &new_shaders {
            println!("{}", n);
        }
    }

    println!(
        "Regression check: {} shaders, 0 regressions, {} fixes, {} new",
        current.len(),
        fixes.len(),
        new_shaders.len()
    );
}
