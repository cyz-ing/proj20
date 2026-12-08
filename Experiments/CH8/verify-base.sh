#!/usr/bin/env bash
set -euo pipefail
cd /baseline
git rev-parse HEAD
for crate in tg-rcore-tutorial-kernel-alloc tg-rcore-tutorial-kernel-vm tg-rcore-tutorial-easy-fs; do
    cp -r "/results/src/$crate/." "$crate/src/"
done
status=0
for chapter in {1..7}; do
    crate="tg-rcore-tutorial-ch$chapter"
    cp -r "/results/src/$crate/." "$crate/src/"
    if ! (cd "$crate" && timeout 300 bash test.sh base) 2>&1 | tee "/results/ch$chapter-base.log"; then
        status=1
    fi
done
exit "$status"
