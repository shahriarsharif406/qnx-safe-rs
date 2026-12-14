#!/usr/bin/env bash
# Type-checks the crate for the real QNX 8.0 target. Needs nightly Rust + rust-src
# (std for QNX is Tier 3, built from source). `check` does not link, so this
# works even WITHOUT the QNX SDP installed.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v rustup >/dev/null 2>&1; then
  if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
fi
if ! command -v rustup >/dev/null 2>&1; then
  echo "rustup not found - installing (one time, ~1 min)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
  . "$HOME/.cargo/env"
fi
rustup toolchain install 1.97.0 --profile minimal -c rust-src
export RUSTC_BOOTSTRAP=1   # allow -Zbuild-std on the pinned stable (nightly 1.102 dropped the qnx800 targets from its list)
cargo +1.97.0 check -Zbuild-std=std,panic_abort --target x86_64-pc-nto-qnx800 --lib
cargo +1.97.0 check -Zbuild-std=std,panic_abort --target aarch64-unknown-nto-qnx800 --lib
echo "OK: src/qnx.rs type-checks for QNX 8.0 (x86_64 and aarch64)."
