#!/usr/bin/env bash
set -euo pipefail

cd /baseline
git rev-parse HEAD
rustc -V
qemu-system-riscv64 --version

cp /results/src/{main,process}.rs tg-rcore-tutorial-ch4/src/
cp /results/src/tg-rcore-tutorial-kernel-alloc/lib.rs tg-rcore-tutorial-kernel-alloc/src/lib.rs
cp /results/src/tg-rcore-tutorial-kernel-vm/lib.rs tg-rcore-tutorial-kernel-vm/src/lib.rs
cp /results/src/tg-rcore-tutorial-kernel-vm/space/{mapper,mod}.rs tg-rcore-tutorial-kernel-vm/src/space/

cd tg-rcore-tutorial-ch4
timeout 300 bash test.sh exercise 2>&1 | tee /results/exercise.log
timeout 300 bash test.sh base 2>&1 | tee /results/base.log

probe_user_dir=$(mktemp -d)
tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
export TG_USER_DIR="$probe_user_dir"
cp /results/mmap_probe.rs "$TG_USER_DIR/src/bin/ch4_unmap2.rs"
timeout 300 bash test.sh exercise 2>&1 | tee /results/reclaim.log
grep -F 'CH4-B release, rollback and remap passed' /results/reclaim.log
