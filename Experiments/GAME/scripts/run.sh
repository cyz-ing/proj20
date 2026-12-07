#!/usr/bin/env bash
# 启动 ch4 用户态俄罗斯方块（第 1 批）。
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

export TG_USER_DIR="$GAME_USER"
cd "$CH4"
exec cargo run
