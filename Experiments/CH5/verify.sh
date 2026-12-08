#!/usr/bin/env bash
set -euo pipefail

cd /baseline
git rev-parse HEAD
rustc -V
qemu-system-riscv64 --version
cp /results/src/{main,process,processor}.rs tg-rcore-tutorial-ch5/src/
for crate in tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm; do
    cp -r "/results/src/$crate/." "$crate/src/"
done
cd tg-rcore-tutorial-ch5
timeout 300 bash test.sh exercise 2>&1 | tee /results/exercise.log
timeout 300 bash test.sh base 2>&1 | tee /results/base.log

grep -F 'ch5 Usertests passed!' /results/exercise.log
grep -F 'Test ch5_stride in Process' /results/exercise.log | grep -F 'exited with code 0'

probe_user_dir=$(mktemp -d)
tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
export TG_USER_DIR="$probe_user_dir"
cp /results/process_probe.rs "$TG_USER_DIR/src/bin/ch5_setprio.rs"
timeout 300 bash test.sh exercise 2>&1 | tee /results/process.log
grep -F 'CH5 spawn path, fork isolation and unmap passed' /results/process.log
grep -F 'ch5 Usertests passed!' /results/process.log
