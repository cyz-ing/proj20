# CH3 `sys_trace`

本实验在 `tg-rcore-tutorial-ch3` 的 `main.rs` 和 `task.rs` 中实现了 `sys_trace`（调用号 `410`）。分时运行的用户任务可以在本任务的应用加载区或用户栈内读写一个字节，也可以查询自己的系统调用次数。2026 年 12 月 8 日在 Debian 12 容器中用 Rust 1.100.1 构建 RISC-V 64 内核并运行 QEMU 7.2.22。官方练习通过 7/7 条规则，基础回归通过 4/4 条规则，加入补充测例后官方练习再次通过 7/7 条规则，新增的 9 条断言也全部通过。

## 实验目标与核心原理

读代码时，我先找这次调用归哪个任务，再看调用号和参数怎么进入 Rust 函数。这样可以把分时运行、任务计数和字节读写对应到下面三处实现。 [课程练习规范](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch3/exercise.md)

| 要解决的问题 | 操作系统概念与 Rust 实现 | 代码位置与行为 |
| --- | --- | --- |
| 内核怎么找到发起调用的任务 | 用户态执行 `ecall` 后陷入内核。调度循环借用当前任务的控制块（TCB），用 `&mut self` 进入 `handle_syscall`，可以更新这一个 TCB 的状态。 | [调度循环](src/main.rs#L124-L153) · [系统调用入口](src/task.rs#L103-L117)。从 `a7` 取调用号，`trace` 的三个参数来自 `a0`–`a2`。 |
| 切换回来后怎么接着记数 | 每个 TCB 持有自己的定长计数数组。`syscall_index` 用 `Option<usize>` 表示某个调用号是否有对应槽位。 | [TCB 与初始化](src/task.rs#L21-L88) · [记账](src/task.rs#L118-L125) · [查询](src/task.rs#L148-L174)。`request = 2` 返回本任务的计数，未调用或未知编号返回 `0`。 |
| 一个地址上怎么只读写一个字节 | 先检查地址是否属于当前任务的 2 MiB 应用加载槽或 8 KiB 用户栈，再在 `unsafe` 块中用 `u8` 裸指针访问。 | [`trace`](src/task.rs#L152-L175)。`request = 0` 读回 `0`–`255`，`request = 1` 写入 `data as u8` 并返回 `0`。地址越界或请求号无效时返回 `-1`。 |

## 实现过程

1. **按任务记账。** 基线的 `Trace` 是返回 `-1` 的占位实现。我在 TCB 里为 `write`、`exit`、`sched_yield`、`clock_gettime`、`trace` 各留一个计数槽位，初始化时清零。去掉占位处理的注册后，`handle_syscall` 先记账，再把 `trace` 交给当前 TCB，因此本次查询也计入。专项测试的两个任务各自通过了计数断言。 [入口初始化](src/main.rs#L98-L112) · [TCB 与初始化](src/task.rs#L21-L88) · [记账与分发](src/task.rs#L118-L125) · [关键用例](#关键用例)
2. **约束地址和写入宽度。** 原先的占位实现没有读写逻辑。收到地址后先检查它是否属于当前任务，再用 `u8` 指针访问。这样可以按请求限制访问范围和写入宽度，空地址读写和相邻字节检查都已通过。 [范围检查与读写](src/task.rs#L152-L175) · [关键用例](#关键用例)
3. **确认 QEMU 运行了新增断言。** 首次补充验证复用了原用户程序，输出里没有新增断言的通过标记。脚本改用独立的 `TG_USER_DIR`，复制源码时排除旧的 `target`，再检查两个程序各自的完成标记。两个标记都出现在本次复跑中。 [重建与标记检查](verify.sh#L13-L24)

## AI 协作

这一轮我用 Codex 复核已有实现的计数预期，给它看了 `handle_syscall` 的分发代码和 `ch3_sleep1` 的补充断言。它建议把两次查询之间的调用逐条数一遍。我查到计数更新在请求处理之前，所以中间三次返回 `-1` 的请求和一次返回 `0` 的请求都要计入，最后一次查询也要加一。QEMU 复跑时，`ch3_sleep1` 执行到了断言后的完成标记，我据此在结果表里写下 `1 + 4 + 1 = 6`。 [记账与分发](src/task.rs#L118-L125) · [补充断言和完成标记](verify.sh#L17-L24)

## 测试与结果

### QEMU 测试总览

```mermaid
flowchart LR
    A["应用 CH3 源码<br/>Cargo 构建并启动 QEMU"] --> B["官方练习<br/>7/7 条规则通过"]
    B --> C["基础回归<br/>4/4 条规则通过"]
    C --> D["重建用户程序后复跑练习<br/>7/7 条规则通过<br/>9/9 条补充断言通过"]
```

| 测试项目 | 测试范围 | 统计单位 | 执行 | 通过 | 失败 | 对应内核代码 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| 官方练习 | 取时、休眠、`trace` 读写和计数 | 输出规则 | 7 | 7 | 0 | [取时](src/main.rs#L275-L291) · [系统调用分发](src/task.rs#L103-L145) · [`trace`](src/task.rs#L152-L175) |
| 基础回归 | A、B、C 三个让出 CPU 的任务均完成，且未出现失败标记 | 输出规则 | 4 | 4 | 0 | [调度循环](src/main.rs#L124-L192) · [让出 CPU 的返回分支](src/task.rs#L127-L135) |
| 加入补充测例后复跑官方练习 | 同一套练习输出规则 | 输出规则 | 7 | 7 | 0 | [系统调用分发](src/task.rs#L103-L145) · [`trace`](src/task.rs#L152-L175) |
| `ch3_sleep1` 补充断言 | 查询计数、非法请求、空地址读写和未知调用号 | Rust 断言 | 6 | 6 | 0 | [记账顺序](src/task.rs#L118-L125) · [返回值](src/task.rs#L152-L175) |
| `ch3_trace` 补充断言 | 写入结果、低 8 位、相邻字节 | Rust 断言 | 3 | 3 | 0 | [单字节读写](src/task.rs#L154-L170) |

### 关键用例

两组补充程序都在通过各自的 `assert_eq!` 后输出完成标记，脚本逐一检查了这两个标记。 [断言与标记检查](verify.sh#L17-L24)

| 输入 | 预期结果 | 本次结果 | 验证位置 |
| --- | --- | --- | --- |
| `ch3_sleep1` 首次查询 `410`，再执行非法请求、空地址读、空地址写、查询未知调用号，最后再次查询 `410` | 首次 `1`，中间返回值依次为 `-1`、`-1`、`-1`、`0`。最后查询计入自身，返回 `1 + 4 + 1 = 6`。 | 六条断言通过，末次查询返回 `6`。 | [补充测例](verify.sh#L17) · [计数更新与分发](src/task.rs#L118-L125) |
| `ch3_trace` 从 `[0, 17]` 开始，用 `trace` 向首字节写入 `0x1ff`，再读回两个字节 | 写入返回 `0`，随后读回 `[255, 17]`。 | 三条断言通过，两个字节分别读回 `255` 和 `17`。 | [补充测例](verify.sh#L18) · [单字节读写](src/task.rs#L154-L170) |

同一次补充验证还通过了 `ch3_trace` 原有的两次针对 `SYS_TRACE` 的计数断言，查询值分别为 `2` 和 `7`。它们和 `ch3_sleep1` 的 `1`、`6` 分别对应两个任务自身的调用顺序。 [官方追踪测例](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-user/src/bin/ch3_trace.rs#L29-L44)

### 运行与复跑

| 项目 | 内容 |
| --- | --- |
| 测试环境 | Windows 上的 Docker Desktop，Debian 12.15 容器，Rust/Cargo 1.100.1，目标 `riscv64gc-unknown-none-elf`，QEMU 7.2.22，用户程序 0.4.10，检查器 0.4.8 |
| 基线 | `tg-rcore-tutorial` 提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，验证时用本章的 `src/main.rs`、`src/task.rs` 覆盖对应文件 |
| 执行目录 | 从仓库根目录启动容器，脚本在容器的 `/baseline/tg-rcore-tutorial-ch3` 执行 |
| 章内命令 | `cargo run --features exercise` 启动练习。`verify.sh` 依次运行 `bash test.sh exercise`、`bash test.sh base`，以及加入补充断言后的 `bash test.sh exercise`。 |
| 本次结论 | 三轮共检查 18 条输出规则，通过 18 条。新增断言执行 9 条，通过 9 条。失败 0 项。 |

首次准备镜像时，从仓库根目录执行下面两条命令。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch3-verification:local Environment-deployment/Verification
```

本次复跑在仓库根目录执行了下面的 PowerShell 命令。源码以只读方式挂载，中间输出保存在容器的 `/results`，容器退出时一并清理。 [验证脚本](verify.sh)

```powershell
$ch3 = (Resolve-Path 'Experiments/CH3').Path
$run = 'set -e; cat /etc/debian_version; cargo -V; mkdir -p /results; cp -r /experiment/src /results/; bash /experiment/verify.sh'
docker run --rm --mount "type=bind,source=$ch3,target=/experiment,readonly" proj20-ch3-verification:local bash -c $run
```

## 学习收获

- 我能沿着 `ecall` 找到当前任务的 `handle_syscall`，指出在哪里读调用号、更新计数、把返回值写回 `a0`。给我一串 `trace` 请求，我能按记账顺序算出每次查询的结果。 [入口](src/main.rs#L148-L153) · [分发与返回](src/task.rs#L103-L140)
- 我能用两个相邻的 `u8` 检查写入宽度，先算出一个整数转成 `u8` 后的值，再通过复跑核对目标字节和相邻字节。 [字节写入断言](verify.sh#L18)
