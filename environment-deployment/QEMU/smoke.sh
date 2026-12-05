#!/bin/sh
set -eu

qemu-system-riscv64 --version

log=$(mktemp)
trap 'rm -f "$log"' EXIT

if timeout --kill-after=5s 20s qemu-system-riscv64 \
    -machine virt -m 128M -smp 1 -bios default \
    -display none -monitor none -serial stdio -kernel smoke.elf >"$log" 2>&1; then
    cat "$log"
else
    status=$?
    cat "$log" >&2
    printf 'QEMU smoke test exited with status %s\n' "$status" >&2
    exit "$status"
fi

# Serial consoles may emit CRLF. Normalize line endings before exact matching.
if ! tr -d '\r' <"$log" | grep -qxF 'PROJ20 QEMU RV64 BOOT OK'; then
    printf 'The RV64 guest did not print its boot marker\n' >&2
    exit 1
fi
