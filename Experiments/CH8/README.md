# CH8 mutex 与 semaphore 死锁检测

本实验在 `tg-rcore-tutorial-ch8` 的 `main.rs`、`process.rs`、`processor.rs` 中接入死锁检测，并在 `deadlock.rs` 实现资源记录与判断。进程可以通过 `enable_deadlock_detect`（调用号 `469`）启用检测。`mutex_lock` 和 `semaphore_down` 在入队前拒绝会形成死锁的请求，返回 `-0xDEAD`。2026 年 12 月 8 日在 Debian 12 容器中用 Rust 1.100.1 构建，在 QEMU 7.2.22 中通过 CH8 练习 25/25 条和基础回归 22/22 条规则。检测算法 3 个宿主测试及 CH1–CH7 基础回归也通过。

## 实验目标与核心原理

我先分清线程正在等什么、各自手里有什么，再判断有没有线程能先完成并释放资源。本章按进程开启检测，分别分析 mutex 和 semaphore 内部的依赖。 [课程练习规范](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch8/exercise.md)

| 要解决的问题 | 操作系统概念与 Rust 实现 | 代码位置与行为 |
| --- | --- | --- |
| 检测开关和资源归谁 | `Process` 保存开关以及两份独立的 `Resources`。`Vec<usize>` 记录每个资源的可用数量，`BTreeMap` 按线程记录持有量和等待请求。 | [进程字段](src/process.rs#L72-L89) · [默认值](src/process.rs#L217-L225) · [资源状态](src/deadlock.rs#L10-L24) · [开关](src/main.rs#L889-L898)。默认关闭，`0` 关闭、`1` 开启，其他值返回 `-1`。 |
| 如何判断一个请求会不会卡住 | 等待关系指出每个线程在等哪类资源。`would_deadlock(&self, ...)` 只读借用资源记录，把可用许可数复制为临时 `work`，用 `BTreeSet` 保存尚未完成推演的线程。它反复选出当前许可数量足以满足的线程，模拟其完成并把持有量加回 `work`。 | [检测算法](src/deadlock.rs#L26-L55)。推演到请求线程可继续时返回 `false`，没有线程能推进时返回 `true`。 |
| 请求通过后怎样同步资源和队列 | 更新状态用 `&mut self`。`release` 的 `Option<ThreadId>` 表示资源是交给队首等待者，还是回到可用池。 | [状态更新](src/deadlock.rs#L57-L89) · [阻塞返回](src/main.rs#L239-L256)。被唤醒的线程接收资源，从原系统调用返回 `0`。 |

## 实现过程

1. **把检测放在入队之前。** 基线的加锁和申请许可直接尝试获取资源。我在两个系统调用中先检查当前进程的开关，再判断这次请求。判为死锁便返回 `-0xDEAD`，队列不会登记这次请求。官方测例中，同一线程第二次获取同一把 mutex 时收到该返回值。 [获取许可](src/main.rs#L763-L778) · [加锁](src/main.rs#L819-L834) · [关键用例](#关键用例)
2. **用可用数量推演，并处理初值为零的通知。** 一份资源可能有多个许可，推演要看其他线程完成后能释放多少。初值为零且没有持有者时，线程还可以等待同一进程中的其他线程调用 `semaphore_up`。宿主测试分别核对了多许可下可以推进的顺序和无持有者的通知。 [推演条件](src/deadlock.rs#L26-L55) · [宿主测试](detection_tests.rs#L29-L55)
3. **在释放、移交和退出时更新记录。** 只记录获取会让下一次推演读到旧的持有量。我沿解锁和 `semaphore_up` 核对了更新顺序，资源先转给等待者，再把该线程放回就绪队列。线程退出时清理两类记录，并释放它持有的 mutex。 [许可移交](src/main.rs#L744-L759) · [解锁](src/main.rs#L799-L815) · [退出清理](src/processor.rs#L52-L69)

## AI 协作

资源记录和入队前的检测由内核完成。这轮我请 Codex 用三线程测例走一遍 `would_deadlock`。它建议从 `work = [0, 0]` 开始找不需要额外许可就能完成的线程。我对照代码确认第三个线程没有等待请求，且持有资源 0 的一个许可。模拟它完成后，`work[0]` 增到 `1`，原请求可以推进。我用宿主复跑中返回 `false` 的断言核对了这个结论。 [检测算法](src/deadlock.rs#L30-L53) · [多许可测试](detection_tests.rs#L44-L55)

## 测试与结果

### 测试总览

```mermaid
flowchart LR
    A["应用本章源码"] --> B["CH8 QEMU 练习<br/>25/25 条规则"]
    B --> C["CH8 QEMU 基础回归<br/>22/22 条规则"]
    C --> D["检测算法宿主测试<br/>3/3 项"]
    A --> E["独立容器复跑 CH1–CH7<br/>CH1 启动检查 1/1<br/>CH2–CH7 共 62/62 条规则"]
```

| 测试项目 | 测试范围 | 统计单位 | 执行 | 通过 | 失败 | 对应代码或测例 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| CH8 官方练习 | mutex 重复加锁、semaphore 死锁与可推进顺序，以及同轮课程回归 | 输出规则 | 25 | 25 | 0 | [获取许可](src/main.rs#L763-L778) · [加锁](src/main.rs#L819-L834) |
| CH8 基础回归 | 线程、管道和同步原语 | 输出规则 | 22 | 22 | 0 | [线程调用](src/main.rs#L675-L720) · [管道](src/main.rs#L515-L527) · [同步调用返回](src/main.rs#L239-L256) |
| 检测算法 | 两线程环路与移交、零初值通知、多许可下可推进的顺序 | Rust 测试函数 | 3 | 3 | 0 | [宿主测试](detection_tests.rs#L10-L55) · [算法](src/deadlock.rs#L26-L89) |
| CH1 基础回归 | QEMU 输出 `Hello, world!` | 启动检查 | 1 | 1 | 0 | [CH1 启动源码](src/tg-rcore-tutorial-ch1/main.rs) · [回归脚本](verify-base.sh#L10-L16) |
| CH2–CH7 基础回归 | 按章节依次为 5/5、4/4、6/6、14/14、15/15、18/18 | 输出规则 | 62 | 62 | 0 | [前章源码与测试入口](verify-base.sh#L5-L16) |

### 关键用例

| 输入 | 预期结果 | 本次结果 | 验证位置 |
| --- | --- | --- | --- |
| 开启检测后，同一线程对同一个 mutex 连续加锁两次 | 第一次返回 `0`，第二次返回 `-0xDEAD` | 通过两条返回值断言，官方检查器匹配到该用例的通过标记 | [官方 mutex 测例](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-user/src/bin/ch8_deadlock_mutex1.rs#L15-L21) · [加锁分支](src/main.rs#L819-L834) |
| 两个线程各持有一份资源，第一个已在等第二个的资源，此时第二个请求第一个的资源 | 判为死锁。随后第二个线程释放资源时，可移交给第一个等待线程。 | 环路判断和转交后的归属断言均通过 | [两线程宿主测试](detection_tests.rs#L10-L27) · [资源转交](src/deadlock.rs#L70-L85) |
| 信号量可用量为 `0`，还没有持有者，随后由另一线程发布许可 | 初次等待可以入队，发布许可后等待者成为持有者 | 宿主测试通过初次判断和转交断言 | [零初值宿主测试](detection_tests.rs#L29-L42) · [推演条件](src/deadlock.rs#L34-L40) |
| 两类信号量的可用量均为 `0`，第三个线程持有资源 0 的一个许可且无等待请求 | 从 `work = [0, 0]` 开始模拟第三个线程完成，`work[0]` 增至 `1`，请求资源 0 的线程可以继续。 | 宿主测试确认 `would_deadlock` 返回 `false`。 | [三线程多许可测试](detection_tests.rs#L44-L55) · [可用量推演](src/deadlock.rs#L30-L53) |

### 运行与复跑

| 项目 | 内容 |
| --- | --- |
| 测试环境 | Windows 上的 Docker Desktop，Debian 12.15 容器，Rust/Cargo 1.100.1，QEMU 7.2.22，目标 `riscv64gc-unknown-none-elf`，用户程序 0.4.10，检查器 0.4.8 |
| 基线 | `tg-rcore-tutorial` 提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。脚本从 [src](src/) 复制本章、共享 crate 和相应的前章源码。 |
| 执行目录与命令 | 从仓库根目录启动。在容器的 `/baseline/tg-rcore-tutorial-ch8` 执行 `TIMEOUT_SEC=300 bash test.sh exercise` 和 `TIMEOUT_SEC=300 bash test.sh base`，再从 `/baseline` 运行 `cargo test --manifest-path tg-rcore-tutorial-task-manage/Cargo.toml --features thread --test detection_tests`。第二个容器逐章运行 `timeout 300 bash test.sh base`。 |
| 本次结论 | 109 条输出规则、3 个宿主测试和 1 项启动检查全部通过。 |

首次准备 `proj20-ch3-verification:local` 镜像可用 [CH3 的镜像构建命令](../CH3/README.md#运行与复跑)。本次以只读方式挂载源码，中间输出随容器退出清理。 [本章脚本](verify.sh) · [前章回归脚本](verify-base.sh)

```powershell
$ch8 = (Resolve-Path 'Experiments/CH8').Path
$mount = "type=bind,source=$ch8,target=/experiment,readonly"
$run = 'set -e; cat /etc/debian_version; cargo -V; tg-rcore-tutorial-checker --version; mkdir -p /results; cp -r /experiment/src /results/; cp /experiment/detection_tests.rs /results/; bash /experiment/verify.sh'
$base = 'set -e; mkdir -p /results; cp -r /experiment/src /results/; bash /experiment/verify-base.sh'
docker run --rm --mount $mount proj20-ch3-verification:local bash -c $run
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
docker run --rm --mount $mount proj20-ch3-verification:local bash -c $base
```

## 学习收获

- 我能给定几个线程的持有量和等待条件，逐步写出 `work` 的变化，指出哪个请求会被拒绝。 [检测算法](src/deadlock.rs#L26-L55)
- 我能从 `mutex_lock` 追到调度循环，说明 `-0xDEAD` 怎样写回用户寄存器，以及已排队的线程收到资源后怎样继续执行。 [加锁](src/main.rs#L819-L834) · [返回路径](src/main.rs#L239-L256) · [资源转交](src/main.rs#L799-L815)
