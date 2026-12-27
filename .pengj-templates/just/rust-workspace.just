# .pengj-templates/just/rust-workspace.just — common tasks for a multi-crate Rust workspace (managed by the rust-workspace layer)
# Imported by the root justfile based on the selected layers. If the project has its own
# orchestration, set options["just_recipes"] = "none" and keep these recipes in the project-owned area.

# Build the whole workspace (Windows: global queue + Idle priority)
[windows]
build *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; bque run -- cargo build --workspace {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
build *ARGS:
    CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" cargo build --workspace {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Check the whole workspace (clippy warnings are errors)
[windows]
check *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; bque run -- cargo clippy --no-deps --workspace --all-targets --all-features -- -D warnings {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
check *ARGS:
    CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" cargo clippy --no-deps --workspace --all-targets --all-features -- -D warnings {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Test the whole workspace (cargo-nextest)
[windows]
test *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; bque run -- cargo nextest run --workspace --all-features {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
test *ARGS:
    CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" cargo nextest run --workspace --all-features {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Workspace doctests only (cargo-nextest does not run doctests)
[windows]
test-doc *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; bque run -- cargo test --workspace --doc --all-features {{ARGS}}
[unix]
test-doc *ARGS:
    CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" cargo test --workspace --doc --all-features {{ARGS}}

# Benchmark (suspends background builds for a clean CPU environment)
[windows]
bench *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; bque bench -- cargo bench --workspace {{ARGS}}
[unix]
bench *ARGS:
    CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" cargo bench --workspace {{ARGS}}


# Format code (lightweight, no queue)
fmt:
    cargo fmt

# Format check (CI only)
fmt-check:
    cargo fmt --check

# Format only Rust files changed since origin/main (uses rustfmt.toml when present)
[windows]
fmt-diff:
    @$files = @(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs' | Where-Object { $_ -and (Test-Path $_) }); if ($files.Count -eq 0) { exit 0 }; if (Test-Path rustfmt.toml) { rustfmt --config-path rustfmt.toml @files } else { rustfmt @files }
[unix]
fmt-diff:
    @files=$(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs'); if [ -z "$files" ]; then exit 0; fi; if [ -f rustfmt.toml ]; then printf '%s\n' "$files" | xargs rustfmt --config-path rustfmt.toml; else printf '%s\n' "$files" | xargs rustfmt; fi

# Check formatting of Rust files changed since origin/main (uses rustfmt.toml when present)
[windows]
fmt-diff-check:
    @$files = @(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs' | Where-Object { $_ -and (Test-Path $_) }); if ($files.Count -eq 0) { exit 0 }; if (Test-Path rustfmt.toml) { rustfmt --check --config-path rustfmt.toml @files } else { rustfmt --check @files }
[unix]
fmt-diff-check:
    @files=$(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs'); if [ -z "$files" ]; then exit 0; fi; if [ -f rustfmt.toml ]; then printf '%s\n' "$files" | xargs rustfmt --check --config-path rustfmt.toml; else printf '%s\n' "$files" | xargs rustfmt --check; fi

# Regenerate and sync cargo-hakari workspace-hack when .config/hakari.toml exists
[windows]
hakari:
    @if (-not (Test-Path .config/hakari.toml)) { Write-Host 'No .config/hakari.toml found; skipping hakari.'; exit 0 }; cargo hakari generate; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; cargo hakari manage-deps -y; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; cargo hakari verify
[unix]
hakari:
    @if [ ! -f .config/hakari.toml ]; then echo 'No .config/hakari.toml found; skipping hakari.'; exit 0; fi; cargo hakari generate && cargo hakari manage-deps -y && cargo hakari verify

# Check whether cargo-hakari workspace-hack is in sync (read-only)
[windows]
hakari-check:
    @if (-not (Test-Path .config/hakari.toml)) { Write-Host 'No .config/hakari.toml found; skipping hakari-check.'; exit 0 }; cargo hakari generate --diff; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; cargo hakari manage-deps --dry-run; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; cargo hakari verify
[unix]
hakari-check:
    @if [ ! -f .config/hakari.toml ]; then echo 'No .config/hakari.toml found; skipping hakari-check.'; exit 0; fi; cargo hakari generate --diff && cargo hakari manage-deps --dry-run && cargo hakari verify

# Verify cargo-hakari workspace-hack consistency (alias for hakari-check)
hakari-verify: hakari-check

# Prune stale target/ artifacts (keeps recent compiled deps; supports --dry-run / --keep-days / --max-size)
clean-stale *ARGS:
    pengj-templates-cli target prune --dir . {{ARGS}}

# Full CI check (each sub-command takes the lock separately; bque handles re-entrancy)
ci: fmt-check check test