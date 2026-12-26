use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const KNOWN_MISSING: &[(&str, &str)] = &[];

fn upstream_header_path() -> PathBuf {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    Path::new(&manifest_dir)
        .parent()
        .expect("workspace root")
        .join("dxil-spirv-sys")
        .join("dxil-spirv")
        .join("dxil_spirv_c.h")
}

fn extract_upstream_exports(header_text: &str) -> BTreeSet<String> {
    let mut exports = BTreeSet::new();

    for line in header_text.lines() {
        let line = line.trim();
        if !line.starts_with("DXIL_SPV_PUBLIC_API") {
            continue;
        }

        if let Some(paren_pos) = line.find('(') {
            let before_paren = &line[..paren_pos];

            if let Some(name_start) = before_paren.rfind("dxil_spv_") {
                let name = before_paren[name_start..].trim_end_matches(['*', ' ']);
                if !name.is_empty() {
                    exports.insert(name.to_string());
                }
            }
        }
    }
    exports
}

fn read_safe_layer_sources() -> String {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let src_dir = Path::new(&manifest_dir).join("src");
    let mut combined = String::new();
    read_rs_files_recursive(&src_dir, &mut combined);
    combined
}

fn read_rs_files_recursive(dir: &Path, out: &mut String) {
    if !dir.is_dir() {
        return;
    }
    for entry in fs::read_dir(dir).expect("failed to read src directory") {
        let entry = entry.expect("failed to read directory entry");
        let path = entry.path();
        if path.is_dir() {
            read_rs_files_recursive(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            out.push_str(&content);
            out.push('\n');
        }
    }
}

fn source_references_symbol(source: &str, symbol: &str) -> bool {
    for (i, _) in source.match_indices(symbol) {
        let before_ok = i == 0
            || !source.as_bytes()[i - 1].is_ascii_alphanumeric()
                && source.as_bytes()[i - 1] != b'_';
        let after = i + symbol.len();
        let after_ok = after >= source.len()
            || !source.as_bytes()[after].is_ascii_alphanumeric()
                && source.as_bytes()[after] != b'_';
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

#[test]
fn all_upstream_exports_are_wrapped_or_documented() {
    let header_path = upstream_header_path();
    let header_text = fs::read_to_string(&header_path).unwrap_or_else(|e| {
        panic!(
            "failed to read upstream header at {}: {e}\n\
             Is the submodule initialized? Run: git submodule update --init --recursive",
            header_path.display()
        )
    });

    let exports = extract_upstream_exports(&header_text);
    assert!(
        !exports.is_empty(),
        "no upstream exports found — is the header path correct? ({})",
        header_path.display()
    );

    let known_missing: BTreeSet<&str> = KNOWN_MISSING.iter().map(|(name, _)| *name).collect();

    let source = read_safe_layer_sources();

    let mut unwrapped_and_undocumented = Vec::new();

    for func in &exports {
        let is_wrapped = source_references_symbol(&source, func);
        let is_known_missing = known_missing.contains(func.as_str());

        if !is_wrapped && !is_known_missing {
            unwrapped_and_undocumented.push(func.clone());
        }
    }

    if !unwrapped_and_undocumented.is_empty() {
        let mut msg = String::from(
            "\n\nThe following upstream dxil_spv_* functions are neither wrapped \
             in the safe layer nor listed in KNOWN_MISSING:\n\n",
        );
        for f in &unwrapped_and_undocumented {
            msg.push_str(&format!("  - {f}\n"));
        }
        msg.push_str(
            "\nTo fix: either wrap them in the safe layer, or add them to \
             KNOWN_MISSING in tests/api_coverage.rs with a justification.\n",
        );
        panic!("{msg}");
    }

    for (name, _reason) in KNOWN_MISSING {
        assert!(
            exports.contains(*name),
            "KNOWN_MISSING entry '{name}' does not match any upstream export.\n\
             Did upstream remove it? Or is there a typo?\n\
             Remove stale entries from KNOWN_MISSING."
        );
    }

    let mut wrapped_but_still_listed = Vec::new();
    for (name, _) in KNOWN_MISSING {
        if source_references_symbol(&source, name) {
            wrapped_but_still_listed.push(*name);
        }
    }
    if !wrapped_but_still_listed.is_empty() {
        let mut msg = String::from(
            "\n\nThe following KNOWN_MISSING entries are now referenced in the safe layer.\n\
             Please remove them from KNOWN_MISSING:\n\n",
        );
        for f in &wrapped_but_still_listed {
            msg.push_str(&format!("  - {f}\n"));
        }

        eprintln!("{msg}");
    }
}
