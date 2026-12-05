#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

source_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
output_dir="${1:-/tmp/proj20-riscv64}"
target=riscv64gc-unknown-none-elf

mkdir -p -- "$output_dir"
elf="$output_dir/smoke.elf"

rustc --version
rustc --edition 2021 --target "$target" -C panic=abort -C opt-level=2 \
    -C "link-arg=-T$source_dir/link.ld" "$source_dir/smoke.rs" -o "$elf"

header="$(riscv64-unknown-elf-readelf -h "$elf")"
printf '%s\n' "$header"
grep -Eq 'Class:[[:space:]]+ELF64' <<<"$header"
grep -Eq 'Type:[[:space:]]+EXEC' <<<"$header"
grep -Eq 'Machine:[[:space:]]+RISC-V' <<<"$header"
grep -Eq 'Entry point address:[[:space:]]+0x80200000$' <<<"$header"

rust-objcopy -O binary "$elf" "$output_dir/smoke.bin"
test -s "$output_dir/smoke.bin"
printf 'RISC-V 64 裸机交叉编译通过：%s\n' "$elf"
