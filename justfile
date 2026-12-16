# MetaScrub development commands. Run `just` to list them.

set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# List the available commands
default:
    @just --list

# Run everything CI checks, in the same order
check: fmt-check lint test deny

# Format all code
fmt:
    cargo fmt --all

# Check formatting without changing any file
fmt-check:
    cargo fmt --all --check

# Lint with warnings treated as errors (the desktop app: `just gui-check`)
lint:
    cargo clippy --workspace --exclude metascrub-gui --all-targets --locked -- -D warnings

# Run all tests; like CI, fails if exiftool isn't installed or the
# temporary folder doesn't allow extended attributes
test $METASCRUB_REQUIRE_EXIFTOOL="1" $METASCRUB_REQUIRE_FS_ATTRIBUTES="1":
    cargo test --workspace --exclude metascrub-gui --locked

# Check dependency licenses, advisories and sources (needs cargo-deny)
deny:
    cargo deny check

# Regenerate the fixtures and the expected test output; needs ffmpeg and
# heif-enc with the x265 and aom plugins
fixtures $METASCRUB_BLESS="1":
    cargo run -q -p make-fixtures
    cargo test -q -p metascrub --test golden

# Fuzz a target (inspect, jpeg, png, webp, bitmap, tiff, matroska, clean, media, audio, attributes), seeded with the fixtures; needs nightly and cargo-fuzz, Linux or macOS
[working-directory: 'fuzz']
fuzz target seconds="180":
    mkdir -p corpus/{{target}}
    cargo +nightly fuzz run {{target}} corpus/{{target}} ../fixtures/generated/jpeg ../fixtures/generated/png ../fixtures/generated/webp ../fixtures/generated/gif ../fixtures/generated/bmp ../fixtures/generated/tiff ../fixtures/generated/office ../fixtures/generated/pdf ../fixtures/generated/archive ../fixtures/generated/media ../fixtures/generated/audio ../fixtures/generated/ebook -- -max_total_time={{seconds}}

# Fill in the package manager files (packaging/) for a published release,
# into target/manifests/<version>
manifests version:
    curl -fsSL --create-dirs -o target/manifests/{{version}}/SHA256SUMS https://github.com/joaopedro17/metascrub/releases/download/v{{version}}/SHA256SUMS
    cargo run -q -p make-manifests -- {{version}} target/manifests/{{version}}/SHA256SUMS target/manifests/{{version}}

# Run MetaScrub, e.g. `just run inspect photo.jpg`
run *args:
    cargo run -q -p metascrub -- {{args}}

# Build the desktop app's frontend; needs Node and pnpm
[working-directory: 'crates/metascrub-gui/ui']
gui-ui:
    pnpm install --frozen-lockfile
    pnpm build

# Lint and test the desktop app, like CI; needs WebKitGTK on Linux
gui-check: gui-ui
    pnpm --dir crates/metascrub-gui/ui test
    cargo clippy -p metascrub-gui --all-targets --locked -- -D warnings
    cargo test -p metascrub-gui --locked

# Drive the real window end to end; needs tauri-driver (cargo install
# tauri-driver) and, on Linux, WebKitWebDriver (the webkitgtk-webdriver
# package; webkit2gtk-driver before Ubuntu 26.04)
gui-e2e $METASCRUB_E2E="1": gui-ui
    cargo test -p metascrub-gui --features custom-protocol,e2e --locked --test e2e

# Run the desktop app, reloading the window when the frontend changes
[working-directory: 'crates/metascrub-gui/ui']
gui $TAURI_APP_PATH="..":
    pnpm install --frozen-lockfile
    pnpm tauri dev

# Build the desktop app's installers for this system (target/release/bundle)
[unix]
[working-directory: 'crates/metascrub-gui/ui']
gui-bundle $TAURI_APP_PATH="..":
    pnpm install --frozen-lockfile
    pnpm tauri build

# Build the desktop app's installers for this system (target/release/bundle)
# The Windows installer carries the CLI, built first
[windows]
[working-directory: 'crates/metascrub-gui/ui']
gui-bundle $TAURI_APP_PATH="..":
    pnpm install --frozen-lockfile
    cargo build --release --locked -p metascrub
    New-Item -ItemType Directory -Force ../../../target/installer | Out-Null
    Copy-Item ../../../target/release/metascrub.exe ../../../target/installer/
    pnpm tauri build
