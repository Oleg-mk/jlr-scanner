# The two Tauri shell crates, ProwlOne's and ProwlOne DX's: those that need GTK
# and WebKit, which the slim image has not got, and the application core they
# hold (ADR-0047), which reaches the serial transport and so needs libudev, with
# that transport's own tests (2026-12-31). Run inside rust:1.98-bookworm; see
# scripts/preflight.ps1.
# `cargo fmt` is not repeated here: the workspace pass covers these crates too.
set -e
echo "--- system libraries for the shell crates ---"
apt-get update -qq >/dev/null
apt-get install -y -qq libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libudev-dev pkg-config >/dev/null

. /w/scripts/preflight-tree.sh
export CARGO_TARGET_DIR=/w/target/linux-shell$PREFLIGHT_BUILD

echo "--- cargo clippy -D warnings (the shells, the application core, the serial transport) ---"
cargo clippy -p prowlone-shell -p prowlone-dx-shell -p app-core -p transport-serial --all-targets -- -D warnings

echo "--- cargo test (the core's include the end-to-end bench test) ---"
cargo test -p prowlone-shell -p prowlone-dx-shell -p app-core -p transport-serial
