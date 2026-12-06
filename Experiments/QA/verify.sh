#!/usr/bin/env bash
set -euo pipefail

cd /baseline
reference=/repo/Reference-materials/01-参考基线/tg-rcore-tutorial
for crate in tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm tg-rcore-tutorial-easy-fs; do
    cp -r "$reference/$crate/src/." "$crate/src/"
done

case "${1:-}" in
    3|4|5|6|8)
        chapter=$1
        crate=tg-rcore-tutorial-ch$chapter
        cp -r "$reference/$crate/src/." "$crate/src/"
        cd "$crate"
        timeout 300 bash test.sh exercise 2>&1 | tee "/results/ch$chapter-exercise.log"
        timeout 300 bash test.sh base 2>&1 | tee "/results/ch$chapter-base.log"
        if [[ $chapter == 4 ]]; then
            probe_user_dir=$(mktemp -d)
            tar -C "$TG_USER_DIR" --exclude=./target -cf - . | tar -C "$probe_user_dir" -xf -
            export TG_USER_DIR="$probe_user_dir"
            cp /repo/Experiments/CH4-B/mmap_probe.rs "$TG_USER_DIR/src/bin/ch4_unmap2.rs"
            timeout 300 bash test.sh exercise 2>&1 | tee /results/allocator.log
            grep -F 'CH4-B release, rollback and remap passed' /results/allocator.log
        fi
        ;;
    components)
        vm=tg-rcore-tutorial-kernel-vm
        fs=tg-rcore-tutorial-easy-fs
        tasks=tg-rcore-tutorial-task-manage
        mkdir -p "$vm/tests" "$fs/tests" "$tasks/tests"
        cp /repo/Experiments/QA/vm_pages.rs "$vm/tests/vm_pages.rs"
        cp /repo/Experiments/CH6/easy_fs_links.rs "$fs/tests/hard_links.rs"
        cp /repo/Experiments/CH8/detection_tests.rs "$tasks/tests/detection_tests.rs"
        cp "$reference/tg-rcore-tutorial-ch8/src/deadlock.rs" tg-rcore-tutorial-ch8/src/
        cargo test --manifest-path "$vm/Cargo.toml" --test vm_pages 2>&1 | tee /results/kernel-vm.log
        cargo test --manifest-path "$fs/Cargo.toml" --test hard_links 2>&1 | tee /results/easy-fs.log
        cargo test --manifest-path "$tasks/Cargo.toml" --features thread --test detection_tests 2>&1 | tee /results/deadlock.log
        ;;
    *)
        printf 'Usage: %s {3|4|5|6|8|components}\n' "$0" >&2
        exit 2
        ;;
esac
