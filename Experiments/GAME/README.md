# GAME：ch4 俄罗斯方块扩展（交付说明）

## 一句话
在团队 ch4 内核（Sv39 地址空间）上跑一个用户态俄罗斯方块：10×20 棋盘、七种方块、旋转、消行计分、速度递增、游戏结束与重开；内核侧补了非阻塞输入。

## 环境准备（只需一次）
- Windows + VMware Workstation，Ubuntu 22.04 虚拟机（当前机器已装好）。
- 工具链（已装）：Rust 1.100.1（`riscv64gc-unknown-none-elf`、`rust-src`、`llvm-tools`）、QEMU 6.2.0、`tg-rcore-tutorial-checker` 0.4.8、`cargo-binutils` 0.4.0。
- 若换新机器：按 `Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4/rust-toolchain.toml` 装 Rust；`apt install qemu-system-misc`；`cargo install --version 0.4.8 tg-rcore-tutorial-checker`。

## 启动（准确命令）
```bash
cd ~/proj20-game
bash Experiments/GAME/scripts/run.sh
```
- `run.sh` 会自动设置 `TG_USER_DIR=Experiments/GAME/user`、强制重编内核包，然后 `cargo run` 进 QEMU。首次约 10 秒，之后 3 秒左右。
- 不要用 `cargo run` 直接启动，否则会用到官方测试的用户程序集。

## 按键与退出
| 键 | 作用 |
|---|---|
| `A` / `D` | 左移 / 右移 |
| `W` | 旋转（碰撞时不动） |
| `S` | 加速下落（到底即落定） |
| `R` | 重开（棋盘、分数、行数、等级、计时清零） |
| `T` | 演示模式（固定盘面：4 行差一格、lines=90、drop=100ms） |
| `Q` | 退出，终端恢复 |

演示：开局按 `T` → 按 3 次 `S` 看到一次消 4 行 `score=800`；继续按 `S` 会堆到顶部，棋盘中央出现 `GAME OVER` / `PRESS R`。

## 材料索引
| 内容 | 位置 |
|---|---|
| 启动脚本 | `Experiments/GAME/scripts/run.sh` |
| 游戏主程序 | `Experiments/GAME/user/src/bin/ch4_tetris.rs` |
| 规则（可测试） | `Experiments/GAME/tetris/src/logic.rs` |
| 规则单元测试 | `Experiments/GAME/tetris/`（`cargo test`） |
| 测试报告 | `Experiments/GAME/测试记录.md` |
| 归档日志 | `Experiments/GAME/evidence/` |
| 原始运行日志 | `Experiments/GAME/runs/` |
| 输入路径图 | `Experiments/GAME/输入路径说明.md`、`输入路径图.mmd`、`输入路径图.jpg` |
| 规则/玩法说明 | `Experiments/GAME/ch4-俄罗斯方块.md` |
| 进度记录 | `Experiments/GAME/进度记录.md` |
| AI 协作记录 | `Experiments/GAME/AI协作记录.md` |
| 三分钟演示 | `Experiments/GAME/演示脚本.md` |
| ch4 基线复跑记录 | `Experiments/GAME/ch4-验证记录.md` |

## 代码版本与复用来源
- 分支：`game/ch4-tetris`；交付提交 = 包含本 README 的最后一次 commit（`git log -1`）。
- 团队基线：`tg-rcore-tutorial` 固定提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，tarball 校验 `df5c1b2ba213a253019f4661e06d642d25d21925d4325643cffb8463df44e4b7`。
- 用户程序库：`tg-rcore-tutorial-user` 0.4.10；检查器 0.4.8；cargo-binutils 0.4.0。
- 团队 Docker 配置（`Environment-deployment/`）因 Docker Hub 不可达，改为本机等价版本安装；`verify.sh` 原样复用，只把 `/baseline`、`/changes`、`/results` 换成符号链接。
- 本扩展新增：ch4 `read`（非阻塞 + U/W/V 检查）、SBI `console_getchar` 非阻塞、`Experiments/GAME/` 下全部游戏代码与文档。

## 日志不会漏交
`Experiments/GAME/evidence/` 与 `runs/` 均已被 Git 跟踪，可用以下命令核对：
```bash
cd ~/proj20-game && git ls-files Experiments/GAME/evidence
```
仓库 `.gitignore` 只忽略 `/Personal Plan/`，不影响这些日志。

## 不覆盖他人工作
- 只在 `game/ch4-tetris` 分支提交，未改动 `main`。
- 团队原有 `Experiments/CH4-A`、`CH4-B` 日志未修改；本次回归写入新的 `runs/20261208-ch4b/`。
- 内核改动仅“新增”，未删除团队已有逻辑。
