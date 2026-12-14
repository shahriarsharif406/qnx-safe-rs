#!/usr/bin/env bash
# Builds the echo example and tests for QNX 8.0 x86_64 and copies them into a
# QEMU image. Needs the SDP (scripts/01) and Rust 1.97.0 (scripts/03).
set -euo pipefail
cd "$(dirname "$0")/.."
source "$HOME/qnx800/qnxsdp-env.sh"

# The Rust target links with QNX's gcc driver from the SDP.
export CARGO_TARGET_X86_64_PC_NTO_QNX800_LINKER="$QNX_HOST/usr/bin/qcc"
export CARGO_TARGET_X86_64_PC_NTO_QNX800_RUSTFLAGS="-Clink-arg=-Vgcc_ntox86_64_cxx"
export RUSTC_BOOTSTRAP=1
cargo +1.97.0 build -Zbuild-std=std,panic_abort --release \
  --target x86_64-pc-nto-qnx800 --example echo

BIN=target/x86_64-pc-nto-qnx800/release/examples/echo
file "$BIN"

mkdir -p qnx-image && cd qnx-image
mkdir -p local/overlay/bin local/snippets
cp "../$BIN" local/overlay/bin/echo_demo
# Put the binary into the boot image (IFS) as /bin/echo_demo.
printf '[perms=0755] /bin/echo_demo = %s\n' "$PWD/local/overlay/bin/echo_demo" > local/snippets/ifs_files.custom
mkqnximage --type=qemu --arch=x86_64 --build
echo "Done. Boot it with: bash scripts/05-run-qemu.sh   then inside QNX: /bin/echo_demo"
