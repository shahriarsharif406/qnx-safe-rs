#!/usr/bin/env bash
# Boots QNX 8.0 in QEMU, runs the echo demo by itself and saves the raw serial
# log to docs/proof/qnx-run.log (real output, nothing edited).
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p docs/proof
KVM=""; [ -e /dev/kvm ] && KVM="-enable-kvm -cpu host"
( sleep 30; printf 'uname -a\r'; sleep 2; printf '/bin/echo_demo\r'; sleep 6; printf '\001x' ) | \
  sudo qemu-system-x86_64 $KVM -smp 2 -m 1G -display none -vga none -serial mon:stdio \
  -drive file=qnx-image/output/disk-qemu.vmdk,if=ide,id=drv0 \
  -netdev user,id=net0 -device virtio-net-pci,netdev=net0 \
  -object rng-random,filename=/dev/urandom,id=rng0 -device virtio-rng-pci,rng=rng0 \
  -kernel qnx-image/output/ifs.bin 2>&1 | tr -d '\000' > docs/proof/qnx-run.log || true
echo "saved docs/proof/qnx-run.log"; tail -12 docs/proof/qnx-run.log
