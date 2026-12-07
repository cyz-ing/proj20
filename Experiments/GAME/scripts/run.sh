#!/usr/bin/env bash
# 启动 ch4 用户态俄罗斯方块。
# 用法：bash Experiments/GAME/scripts/run.sh
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../.." && pwd)
CH4="$ROOT/Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4"
GAME_USER="$ROOT/Experiments/GAME/user"

if [ ! -d "$CH4" ]; then
    echo "找不到 ch4 目录：$CH4" >&2
    exit 1
fi

# build.rs 只在 cases.toml 变化时重打包；增量编译还可能复用旧的 incbin。
# 每次启动强制重编内核包（约 1~2 秒），保证跑的是当前用户程序。
touch "$GAME_USER/cases.toml"

export TG_USER_DIR="$GAME_USER"
cd "$CH4"
cargo clean -p tg-rcore-tutorial-ch4 >/dev/null 2>&1 || true
exec cargo run
