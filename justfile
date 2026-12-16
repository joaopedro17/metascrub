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

# List the licenses of everything built into the desktop app, crates and
# npm packages (target/installer); needs cargo-about (cargo install
# cargo-about --locked --version 0.9.3 --features cli)
[working-directory: 'crates/metascrub-gui/ui']
gui-licenses:
    pnpm install --frozen-lockfile
    node -e "require('fs').mkdirSync('../../../target/installer', { recursive: true })"
    cargo about generate --fail -c ../about.toml --manifest-path ../Cargo.toml ../../../about.hbs -o ../../../target/installer/THIRD-PARTY-LICENSES.md
    node scripts/third-party.mjs notices ../../../target/installer/THIRD-PARTY-LICENSES.md

# Build the desktop app's installers for this system (target/release/bundle)
[unix]
[working-directory: 'crates/metascrub-gui/ui']
gui-bundle $TAURI_APP_PATH="..": gui-licenses
    pnpm tauri build --config ../installer.conf.json

# Build the desktop app's installers for this system (target/release/bundle)
# The Windows installer carries the CLI, built first
[windows]
[working-directory: 'crates/metascrub-gui/ui']
gui-bundle $TAURI_APP_PATH="..": gui-licenses
    cargo build --release --locked -p metascrub
    Copy-Item ../../../target/release/metascrub.exe ../../../target/installer/
    pnpm tauri build --config ../installer.windows.conf.json

# Redraw the app icons from icons/source/*.svg; the .ico takes the
# simplified drawing up to 32 pixels, macOS gets Apple's margin
[unix]
[working-directory: 'crates/metascrub-gui/ui']
gui-icons:
    #!/usr/bin/env bash
    set -euo pipefail
    out=$(mktemp -d)
    trap 'rm -rf "$out"' EXIT
    src=../icons/source
    pnpm -s tauri icon "$src/logo.svg" -o "$out/full" > /dev/null 2>&1
    pnpm -s tauri icon "$src/logo.svg" -p 48,64,256 -o "$out/large" > /dev/null 2>&1
    pnpm -s tauri icon "$src/logo-small.svg" -p 16,20,24,32 -o "$out/small" > /dev/null 2>&1
    pnpm -s tauri icon "$src/logo-macos.svg" -o "$out/macos" > /dev/null 2>&1
    cp "$out/full/"{128x128.png,icon.png} ../icons/
    cp "$out/small/32x32.png" ../icons/
    cp "$out/macos/icon.icns" ../icons/
    python3 - "$out" ../icons/icon.ico <<'PY'
    import struct, sys
    out, ico = sys.argv[1:]
    sizes = [(n, "small") for n in (16, 20, 24, 32)] + [(n, "large") for n in (48, 64, 256)]
    images = [open(f"{out}/{d}/{n}x{n}.png", "rb").read() for n, d in sizes]
    head = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for (n, _), image in zip(sizes, images):
        head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    open(ico, "wb").write(head + b"".join(images))
    PY
