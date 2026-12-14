#!/usr/bin/env bash
# Boots the QNX 8.0 image from scripts/04 in QEMU (user-mode networking, no
# bridge needed). Uses sudo only for /dev/kvm. Exit QEMU with Ctrl+A then X.
set -euo pipefail
cd "$(dirname "$0")/../qnx-image"
KVM=""; [ -e /dev/kvm ] && KVM="-enable-kvm -cpu host"
exec sudo qemu-system-x86_64 $KVM -smp 2 -m 1G -display none -vga none \
  -serial mon:stdio \
  -drive file=output/disk-qemu.vmdk,if=ide,id=drv0 \
  -netdev user,id=net0 -device virtio-net-pci,netdev=net0 \
  -object rng-random,filename=/dev/urandom,id=rng0 -device virtio-rng-pci,rng=rng0 \
  -kernel output/ifs.bin
