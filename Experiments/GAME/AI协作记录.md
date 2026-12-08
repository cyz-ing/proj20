# GAME AI 协作记录

## 起点
我负责团队 ch4 的俄罗斯方块扩展，基础薄弱：不会 Rust、RISC-V、QEMU，也没用过 Docker 和 Git。

## AI 做了什么
1. **环境**：在本机（Windows + VMware Ubuntu）里装好 Rust 1.100.1、riscv64 目标、QEMU、checker、cargo-binutils；Docker Hub 不通，改用与团队 Dockerfile 等价的原生安装，并用符号链接复现容器内 `/baseline`、`/changes`、`/results` 路径，团队 `verify.sh` 原样执行。
2. **基线复跑**：上游 `d6330a6` 的 tarball 作为 `/baseline`，拷入团队改动后跑 CH4-B（base 6/6、exercise 16/16、回收专项）与 CH4-A（trace 专项），日志在 `runs/20261207-ch4a|ch4b`。
3. **内核改动**：新增非阻塞 `read` 系统调用（无输入返回 -2，用户缓冲区做 U/W/V 权限检查），SBI 的 `getchar` 改为不忙等。
4. **游戏**：规则写成独立可测模块 `tetris/src/logic.rs`，宿主机 10 个单元测试覆盖出生、碰撞、落定、消行、计分、速度、旋转；用户程序负责渲染与按键。
5. **分三批交付**，每批都由我实际试玩后反馈，再进入下一批：
   - 第 1 批：方块太细，井偏窄 → 改成 2 字符宽
   - 第 2 批：3 字符宽太笨重 → 改回 2 字符宽
   - 第 3 批：堆到顶没结束、GAME OVER 想显示在棋盘内 → 加“顶行占用即结束”，文字画进棋盘中央

## 我实际学到的
- Git：`status` 看改动、`add` 选中、`commit` 存档、`log` 看历史；分支 `game/ch4-tetris`
- 跑测试：`bash test.sh base`，看退出码和 `Test PASSED`
- 游戏入口：`bash Experiments/GAME/scripts/run.sh`，按键 A/D/W/S/R/Q

## 结论
AI 负责环境搭建、代码实现、测试与排错；我负责试玩反馈和确认结果。所有改动都在本地 Git 历史里可追溯。

## 输入路径图（2026-12-08）

要求：画出按 A 后游戏如何收到输入并更新画面，区分用户程序和内核，核对函数名。

做法：先 grep 实际源码确认名字（`schedule`、`SyscallContext::read`、`console_getchar`、`uart::getchar`、`user.rs` 的 `read`、`try_shift`/`draw`/`write`），写成 Mermaid `flowchart TD`，两个 `subgraph` 分别圈内核和用户程序；再用 mermaid.ink 渲染成图片，保存 `输入路径图.mmd` 与 `输入路径图.jpg`，说明写在 `输入路径说明.md`。

结论：输入 = UART → trap → `SyscallContext::read` → 用户 `read` 返回 1 → `try_shift` 改坐标 → `draw` 拼整帧 → `write` 刷屏；自动下落靠 `get_time()` 与 `next_drop` 比较。
