#!/usr/bin/env bash
set -euo pipefail

cd /baseline/tg-rcore-tutorial-ch4
git -C /baseline rev-parse HEAD
rustc -V
qemu-system-riscv64 --version
cp /results/src/tg-rcore-tutorial-ch4/src/{main,process}.rs src/
for crate in tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm; do
    cp -r "/results/src/$crate/src/." "/baseline/$crate/src/"
done
timeout 300 bash test.sh base 2>&1 | tee /results/base.log

# Keep the official CH3 trace test and replace only the CH4 mmap-dependent cases.
probe_user_dir=$(mktemp -d)
tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
export TG_USER_DIR="$probe_user_dir"
sed -i '/^\[ch4_exercise\]/,/^\]$/ { /"ch4_\(mmap\|unmap\)/d; }' "$TG_USER_DIR/cases.toml"
cp /results/trace_probe.rs "$TG_USER_DIR/src/bin/ch4_trace.rs"

# Create a user execute-only page and a supervisor-only read/write page.
sed -i '/let mut address_space = AddressSpace::new();/a\
        address_space.map(VPN::new(0x10000)..VPN::new(0x10001), &[0], 0, build_flags("UX__V"));\
        address_space.map(VPN::new(0x10002)..VPN::new(0x10003), &[0], 0, build_flags("__WRV"));' src/process.rs
timeout 300 cargo run --features exercise 2>&1 | tee /results/trace.log
grep -F 'Test trace OK!' /results/trace.log
grep -F 'CH4-A trace permissions and counters passed' /results/trace.log
if grep -Eq 'Panicked at|unsupported trap' /results/trace.log; then
    exit 1
fi
