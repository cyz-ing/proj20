#!/usr/bin/env bash
set -euo pipefail

cd /baseline
git rev-parse HEAD
rustc -V
qemu-system-riscv64 --version
cp /results/src/{main,process,processor,fs,virtio_block}.rs tg-rcore-tutorial-ch6/src/
for crate in tg-rcore-tutorial-easy-fs tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm; do
    cp -r "/results/src/$crate/." "$crate/src/"
done

cd tg-rcore-tutorial-ch6
timeout 300 bash test.sh exercise 2>&1 | tee /results/exercise.log
timeout 300 bash test.sh base 2>&1 | tee /results/base.log
grep -F 'ch6 Usertests passed!' /results/exercise.log

probe_user_dir=$(mktemp -d)
tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
export TG_USER_DIR="$probe_user_dir"
cp /results/link_probe.rs "$TG_USER_DIR/src/bin/ch6_file2.rs"
# Include the CH5 scheduling programs that the stock CH6 case list omits.
sed -i '/^\[ch6_exercise\]/,/^\]$/ {
    /"ch6_usertest"/i\
    "ch5_setprio",\
    "ch5_stride",\
    "ch5_stride0",\
    "ch5_stride1",\
    "ch5_stride2",\
    "ch5_stride3",\
    "ch5_stride4",\
    "ch5_stride5",
}' "$TG_USER_DIR/cases.toml"
sed -i '/    "ch6_file3",/a\
    "ch5_setprio",\
    "ch5_stride",' "$TG_USER_DIR/src/bin/ch6_usertest.rs"
timeout 300 bash test.sh exercise 2>&1 | tee /results/links.log
grep -F 'CH6 cross-page paths and unlinked handles passed' /results/links.log
grep -F 'Test ch5_setprio in Process' /results/links.log | grep -F 'exited with code 0'
grep -F 'Test ch5_stride in Process' /results/links.log | grep -F 'exited with code 0'
grep -F 'ch6 Usertests passed!' /results/links.log

easy_fs=/baseline/tg-rcore-tutorial-easy-fs
mkdir -p "$easy_fs/tests"
cp /results/easy_fs_links.rs "$easy_fs/tests/hard_links.rs"
cd /baseline
cargo test --manifest-path "$easy_fs/Cargo.toml" --test hard_links 2>&1 | tee /results/easy-fs.log
