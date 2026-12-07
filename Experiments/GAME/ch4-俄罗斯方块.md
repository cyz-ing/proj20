# ch4 用户态俄罗斯方块

## 第 1 批（已完成）：棋盘、七种方块、移动、自动下落、碰撞、落定

- 棋盘 10 列 × 20 行。
- 七种方块（I、O、T、S、Z、J、L），出生在顶部，包围盒自动对齐左上。
- `A`/`D` 左右移动，`S` 手动下落，`Q` 退出。
- 每 800 ms 自动下落一格；触底或压到已有方块即落定。
- 碰撞时拒绝移动（`try_shift` 返回 false）。
- 计分和消行逻辑已实现（第 2 批接入界面验收）。

## 运行

```bash
cd ~/proj20-game
bash Experiments/GAME/scripts/run.sh
```

`run.sh` 会把 `TG_USER_DIR` 指向 `Experiments/GAME/user`，官方测试入口（默认 `~/tg-user-0.4.10`）不受影响。

## 代码

| 内容 | 路径 |
|---|---|
| 规则（可测试） | `Experiments/GAME/tetris/src/logic.rs` |
| 宿主机单元测试 | `Experiments/GAME/tetris/`（`cargo test`） |
| 游戏主程序 | `Experiments/GAME/user/src/bin/ch4_tetris.rs` |
| 启动脚本 | `Experiments/GAME/scripts/run.sh` |
| 内核改动 | `tg-rcore-tutorial-ch4/src/main.rs` 的 `read`、`tg-rcore-tutorial-sbi/src/msbi.rs` 的非阻塞 getchar |

## 规则测试

`cd Experiments/GAME/tetris && cargo test`：**9/9 通过**，覆盖：
出生合法、左右墙阻挡、底部阻挡、落定写盘并阻挡新块、消 1 行并下移、消 4 行、计分 100/300/500/800、下落间隔 800→700→…→100、旋转受阻后状态不变。

## 脚本化自测

```bash
cd ~/proj20-game
(sleep 26; printf 'q') | timeout 70 bash Experiments/GAME/scripts/run.sh
```

结果：方块自动下落到第 19 行并落定，新方块从顶部重新出现；退出码 0。

## 已知问题 / 下一批

- 整帧重绘走 SBI 逐字符输出，实测每次下落约 1 秒（逻辑值 800 ms），第 2 批会优化渲染。
- 第 2 批：W 旋转、消行、上方下移、计分界面。
- 第 3 批：速度递增、游戏结束、R 重开、完整退出。
