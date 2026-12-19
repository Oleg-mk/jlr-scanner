# Everything the CI `rust` job runs, for the portable crates. Run inside the
# Rust container; see scripts/preflight.ps1. Fails on the first refusal, so
# the exit code is the answer.
set -e
. /w/scripts/preflight-tree.sh
export CARGO_TARGET_DIR=/w/target/linux

echo "--- cargo fmt --check (the whole workspace, shell crate included) ---"
cargo fmt --all -- --check

# The application core (ADR-0047) reaches the serial transport, which needs
# libudev, so it is checked with the shell, in scripts/preflight-shell.sh.
echo "--- cargo clippy -D warnings ---"
cargo clippy --workspace --exclude prowlone-shell --exclude app-core --exclude transport-serial --all-targets -- -D warnings

echo "--- cargo test ---"
cargo test --workspace --exclude prowlone-shell --exclude app-core --exclude transport-serial
