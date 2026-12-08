#!/usr/bin/env bash
set -euo pipefail
cd /baseline
git rev-parse HEAD
rustc -V
qemu-system-riscv64 --version
cp /results/src/{main,process,processor,fs,virtio_block,deadlock}.rs tg-rcore-tutorial-ch8/src/
for crate in tg-rcore-tutorial-easy-fs tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm; do
    cp -r "/results/src/$crate/." "$crate/src/"
done
cd tg-rcore-tutorial-ch8
TIMEOUT_SEC=300 bash test.sh exercise 2>&1 | tee /results/exercise.log
TIMEOUT_SEC=300 bash test.sh base 2>&1 | tee /results/base.log
grep -iF 'ch8 usertests passed!' /results/exercise.log

cd /baseline
task_manager=tg-rcore-tutorial-task-manage
mkdir -p "$task_manager/tests"
cp /results/detection_tests.rs "$task_manager/tests/detection_tests.rs"
cargo test --manifest-path "$task_manager/Cargo.toml" --features thread --test detection_tests 2>&1 | tee /results/detection.log
