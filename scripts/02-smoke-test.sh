#!/usr/bin/env bash
# Proves the toolchain works: builds a C hello for QNX 8.0 x86_64 and checks KVM.
set -euo pipefail
source "$HOME/qnx800/qnxsdp-env.sh"
ls -l /dev/kvm || echo "WARNING: no /dev/kvm (QEMU will be slow)"
mkdir -p /tmp/t && cd /tmp/t
printf '#include <stdio.h>\nint main(){puts("hello from QNX 8.0");return 0;}\n' > hello.c
qcc -Vgcc_ntox86_64 hello.c -o hello
file hello
echo "Build OK. Next: mkqnximage --type=qemu --build && mkqnximage --run"
