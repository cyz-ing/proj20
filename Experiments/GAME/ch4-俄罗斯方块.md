# ch4 用户态俄罗斯方块

## 进度

### 第 1 批（完成）：棋盘、七种方块、移动、自动下落、碰撞、落定
- 棋盘 10 列 × 20 行，每格 3 字符宽。
- 七种方块，`A`/`D` 移动，`S` 手动下落，触底或压块即落定；碰撞拒绝移动。

### 第 2 批（完成）：旋转、消行、计分
- `W` 旋转，碰撞时拒绝并保持原状。
- 满行消除，上方整体下移；1/2/3/4 行分别加 100/300/500/800 分。
- 状态栏显示 `score`、`lines`、当前下落间隔。

### 第 3 批（待做）
- 速度递增（每 10 行 -100ms，最低 100ms；逻辑已实现，待验收）。
- 游戏结束、`R` 重开、完整退出。

## 运行

```bash
cd ~/proj20-game
bash Experiments/GAME/scripts/run.sh
```

按键：`A` 左移、`D` 右移、`W` 旋转、`S` 加速下落、`Q` 退出。

`run.sh` 会把 `TG_USER_DIR` 指向 `Experiments/GAME/user`，并强制重编内核包，保证跑的是最新程序；官方测试入口不受影响。

## 代码

| 内容 | 路径 |
|---|---|
| 规则（可测试） | `Experiments/GAME/tetris/src/logic.rs` |
| 单元测试 | `Experiments/GAME/tetris/`（`cargo test`） |
| 游戏主程序 | `Experiments/GAME/user/src/bin/ch4_tetris.rs` |
| 启动脚本 | `Experiments/GAME/scripts/run.sh` |
| 内核改动 | ch4 `read`（非阻塞 + 用户地址 U/W/V 检查）、SBI `getchar` 非阻塞 |

## 规则测试

`cd Experiments/GAME/tetris && cargo test`：**10/10 通过**，覆盖出生、墙/底阻挡、落定、消 1/4 行、1/2/3/4 行计分、下落间隔 800→100、旋转受阻、以及“落块→消行→加分”的完整路径。

## 自测记录

- 第 1 批：26 秒无输入，方块落到第 19 行并落定，新方块从顶部出现（`runs/20261207-tetris/batch1-run.log`）。
- 旋转：`W` 把横向 I 转成纵向，继续下落（`batch1-rotate.log`）。
- 当前批次：3 字符宽渲染（32 列宽）、`S` 连按不会丢键（UART 缓冲 16 字节，需慢速输入）。

## 已知问题

- 输入是一次一个字符的 UART，脚本化快速连发会丢键；真人按键不受影响。
- 整帧重绘走 SBI 逐字符输出，下落比设置值略慢；第 3 批会评估优化。
