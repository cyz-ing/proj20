#!/usr/bin/env bash
set -euo pipefail

cd /baseline/tg-rcore-tutorial-ch3
git -C /baseline rev-parse HEAD
rustc -V
qemu-system-riscv64 --version
cp /results/src/tg-rcore-tutorial-ch3/src/{main,task}.rs src/

timeout 300 bash test.sh exercise 2>&1 | tee /results/exercise.log
timeout 300 bash test.sh base 2>&1 | tee /results/base.log

# Extend the userspace tests only in this disposable verification container.
probe_user_dir=$(mktemp -d)
tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
export TG_USER_DIR="$probe_user_dir"
sed -i '/let start = get_time();/i\    assert_eq!(1, user_lib::count_syscall(410));\n    assert_eq!(-1, user_lib::trace(3, 0, 0));\n    assert_eq!(-1, user_lib::trace(0, 0, 0));\n    assert_eq!(-1, user_lib::trace(1, 0, 0));\n    assert_eq!(0, user_lib::count_syscall(usize::MAX));\n    assert_eq!(6, user_lib::count_syscall(410));\n    println!("Trace request and task count checks OK!");' "$TG_USER_DIR/src/bin/ch3_sleep1.rs"
sed -i '/println!("Test trace OK!");/i\    let mut bytes = [0u8, 17];\n    let ptr = bytes.as_mut_ptr() as usize;\n    assert_eq!(0, user_lib::trace(1, ptr, 0x1ff));\n    assert_eq!(255, user_lib::trace(0, ptr, usize::MAX));\n    assert_eq!(17, user_lib::trace(0, ptr + 1, 0));\n    println!("Trace byte width checks OK!");' "$TG_USER_DIR/src/bin/ch3_trace.rs"

grep -Fq 'Trace request and task count checks OK!' "$TG_USER_DIR/src/bin/ch3_sleep1.rs"
grep -Fq 'Trace byte width checks OK!' "$TG_USER_DIR/src/bin/ch3_trace.rs"
timeout 300 bash test.sh exercise 2>&1 | tee /results/edge.log
grep -F 'Trace request and task count checks OK!' /results/edge.log
grep -F 'Trace byte width checks OK!' /results/edge.log
