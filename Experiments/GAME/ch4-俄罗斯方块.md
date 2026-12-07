# ch4 用户态俄罗斯方块

## 规则

- 棋盘 10 列 × 20 行，每格 2 字符宽。
- 七种方块，出生在顶部；碰撞时拒绝移动/旋转。
- 按键：`A` 左移、`D` 右移、`W` 旋转、`S` 加速下落、`R` 重开、`Q` 退出。
- 满行消除，上方下移；一次消 1/2/3/4 行加 100/300/500/800 分。
- 初始 800 ms 下落一格；每累计消 10 行减 100 ms，最低 100 ms。
- 新方块在出生点放不下时游戏结束，显示 `*** GAME OVER ***`；`R` 清空棋盘、分数、行数、等级与计时后重开。

## 运行

```bash
cd ~/proj20-game
bash Experiments/GAME/scripts/run.sh
```

`run.sh` 把 `TG_USER_DIR` 指向 `Experiments/GAME/user`，并强制重编内核包，保证跑最新程序；官方测试入口（默认 `~/tg-user-0.4.10`）不受影响。

## 代码

| 内容 | 路径 |
|---|---|
| 规则（可测试） | `Experiments/GAME/tetris/src/logic.rs` |
| 单元测试 | `Experiments/GAME/tetris/`（`cargo test`） |
| 游戏主程序 | `Experiments/GAME/user/src/bin/ch4_tetris.rs` |
| 启动脚本 | `Experiments/GAME/scripts/run.sh` |
| 内核改动 | ch4 `read`（非阻塞 + 用户地址 U/W/V 检查）、SBI `getchar` 非阻塞 |

## 规则测试

`cd Experiments/GAME/tetris && cargo test`：**10/10 通过**。

覆盖：出生合法、左右墙阻挡、底部阻挡、落定写盘并阻挡新块、消 1 行并下移、消 4 行、1/2/3/4 行计分、下落间隔 800→700→…→100、旋转受阻保持原状、落块→消行→加分的完整路径。

## 端到端自测

| 场景 | 结果 | 日志 |
|---|---|---|
| 26 s 无输入 | 方块落到底部并落定，新方块从顶部出现 | `runs/20261207-tetris/batch1-run.log` |
| `W` 旋转 | 横向 I 转纵向后继续下落 | `batch1-rotate.log` |
| 连续硬降堆满 | 20 行全满触发 `GAME OVER`，共 281 帧显示结束画面 | `batch3-gameover.log` |
| 结束后按 `R` | 棋盘清空（只剩新方块），score/lines/level 归零 | 同上 |
| `Q` 退出 | 退出码 0，终端恢复 | 同上 |

## 已知问题

- 输入是 UART 逐字符，脚本化快速连发会丢键（缓冲 16 字节）；真人按键不受影响。
- 整帧重绘走 SBI 逐字符输出，实测下落略慢于标称值（约 1 s/格 vs 800 ms）；不影响判定。
- 速度递增挂在 `lines` 上，靠单元测试覆盖；界面显示 `drop=700ms` 等可直接观察。
