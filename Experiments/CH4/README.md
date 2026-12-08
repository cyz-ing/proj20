# CH4 虚拟地址翻译与匿名映射

本实验在 `tg-rcore-tutorial-ch4` 中实现基于 Sv39 页表的单字节 `trace`、按进程统计调用次数，以及匿名映射 `mmap` 和解除映射 `munmap`。改动涉及 `main.rs`、`process.rs`、内核虚存组件和分配器。2026 年 12 月 8 日串行复跑时，在 Debian 12 容器中用 Rust 1.100.1 构建 RISC-V 64 内核并运行 QEMU 7.2.22。两次基础回归均通过 6/6 条规则，原版练习与加入回收探针后的练习均通过 16/16 条规则。

## 实验目标与核心原理

我从用户程序传进来的地址开始追踪。CH4 的用户地址需要先经过当前进程的页表，知道它对应哪一页、该页允许什么操作，才能确定该读写哪一个字节。 [课程练习规范](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4/exercise.md)

| 要解决的问题 | 操作系统概念与 Rust 实现 | 代码位置与行为 |
| --- | --- | --- |
| 怎样把用户地址变成可以使用的指针 | Sv39 页表把虚拟页号映射到物理页号。`translate::<u8>` 用 `Option<NonNull<u8>>` 表示翻译成功或找不到符合要求的页。 | [地址与权限检查](src/main.rs#L574-L600) · [页表翻译](src/tg-rcore-tutorial-kernel-vm/space/mod.rs#L256-L277)。先检查 Sv39 地址是否规范，再查页表。读要求 `U/R/V`，写要求 `U/W/V`。 |
| 进程切换后怎样继续计数 | 每个 `Process` 持有自己的 `BTreeMap`，进入系统调用时通过可变借用更新对应计数。 | [分发前记账](src/main.rs#L246-L257) · [计数与查询](src/process.rs#L150-L172)。查询 `trace` 次数时已经计入本次调用。 |
| 怎样建立和撤销匿名映射 | 映射以 4 KiB 为单位。`page_range` 用 `checked_add` 检查结束地址，用 `Option` 传回页区间或失败。 | [范围检查与映射](src/process.rs#L174-L218) · [解除映射](src/process.rs#L225-L237) · [系统调用返回值](src/main.rs#L609-L631)。有效区间按页覆盖，成功返回 `0`，参数检查或建立映射失败则返回 `-1`。 |

## 实现过程

1. **把权限检查放在翻译阶段。** `trace` 读写先按请求挑选 `VmFlags`，确认地址格式，再让 `translate` 检查页表权限。有结果才进入 `unsafe` 读写，写入只保留低 8 位。专项验证了只读、仅执行、内核专用、未映射和非规范地址。 [`trace` 实现](src/main.rs#L574-L600) · [权限探针](trace_probe.rs#L22-L41)
2. **分配失败时撤销本次映射。** `mmap` 先检查起始地址对齐、保护位和重叠。合法的零长度请求直接返回成功。普通请求逐页分配清零页，失败时归还当前分到的资源，并撤销这次已经建立的页映射。探针申请超过内核堆容量的 64 MiB，失败后能在同一地址重新申请 4 KiB。 [申请与回滚](src/process.rs#L195-L218) · [单页建立映射](src/tg-rcore-tutorial-kernel-vm/space/mod.rs#L86-L106) · [回滚探针](mmap_probe.rs#L35-L39)
3. **先验证整个区间，再回收物理页。** `munmap` 先检查每一页是否已映射且对用户可见，再清除页表项，回收带匿名标志的数据页以及空的下级页表，最后刷新 TLB。跨过未映射页的请求会被整体拒绝。 [区间预查](src/process.rs#L225-L237) · [回收与 TLB 刷新](src/tg-rcore-tutorial-kernel-vm/space/mod.rs#L108-L180) · [部分解除与重映射探针](mmap_probe.rs#L19-L33)

## AI 协作

匿名映射的分配和回滚由内核实现。这轮我请 Codex 帮我梳理某一页分配失败后的清理边界。它建议分别追踪失败的这一页和此前已映射的页，再用原地址检查清理结果。我沿代码确认，`try_map_page` 在建表失败时归还这一页并清理空页表，`map_anonymous` 则撤销从起点到失败页之前的映射。QEMU 专项中，64 MiB 申请失败后，起始地址读不到字节，紧接着在同一地址申请 4 KiB 成功。 [单页失败处理](src/tg-rcore-tutorial-kernel-vm/space/mod.rs#L87-L106) · [已映射区间回滚](src/process.rs#L209-L217) · [回滚探针](mmap_probe.rs#L35-L39)

## 测试与结果

### QEMU 测试总览

```mermaid
flowchart LR
    A["两阶段分别在独立容器构建内核"] --> B["trace 阶段基础回归<br/>6/6 条规则"]
    B --> C["权限与计数探针<br/>20/20 条断言"]
    A --> D["mmap 阶段原版练习与基础回归<br/>16/16、6/6 条规则"]
    D --> E["加入回收探针复跑练习<br/>16/16 条规则、183/183 条断言"]
```

| 测试项目 | 测试范围 | 统计单位 | 执行 | 通过 | 失败 | 对应内核代码 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| 两阶段基础回归 | 每阶段分别检查六条规则，覆盖任务输出和 `sbrk` | 输出规则 | 12 | 12 | 0 | [系统调用分发](src/main.rs#L246-L268) · [堆顶调整](src/process.rs#L239-L277) |
| trace 权限与计数探针 | 请求号、按进程计数、单字节写入及地址权限 | Rust 断言 | 20 | 20 | 0 | [记账](src/process.rs#L163-L172) · [`trace`](src/main.rs#L574-L600) |
| 原版官方练习 | 取时、休眠、`trace`、`mmap` 和 `munmap` | 输出规则 | 16 | 16 | 0 | [`trace` 与映射入口](src/main.rs#L574-L631) |
| 加入回收探针后复跑练习 | 同一套练习输出规则，用回收探针替换原 `ch4_unmap2` | 输出规则 | 16 | 16 | 0 | [映射与解除映射](src/process.rs#L195-L237) |
| 匿名页回收探针 | 零长度、地址和长度边界、跨空洞、部分解除、回滚及反复申请 | Rust 断言 | 183 | 183 | 0 | [范围检查](src/process.rs#L174-L192) · [映射与回收](src/tg-rcore-tutorial-kernel-vm/space/mod.rs#L86-L180) |

### 关键用例

| 输入 | 预期结果 | 本次结果 | 验证位置 |
| --- | --- | --- | --- |
| 先后两次查询 `SYS_TRACE`，中间发出非法请求与未知调用号查询 | 两次计数分别为 `1`、`4`，中间请求分别返回 `-1`、`0`。 | 四条计数相关断言通过，非法请求也计入自身调用次数。 | [计数断言](trace_probe.rs#L16-L20) |
| 用 `trace` 访问值为 `47` 的只读字节，再访问仅执行、内核专用、未映射或非规范地址 | 只读字节读回 `47`、写入返回 `-1`。其余读写均返回 `-1` | 权限断言全部通过。栈上另测 `0x1ff` 写入后读回 `255`，相邻字节仍为 `23`。 | [地址权限与写入断言](trace_probe.rs#L22-L43) |
| 申请 `2 × 4096 + 1` 字节，尝试解除四页，再解除中间页 | 按三页建立映射。跨空洞的解除返回 `-1`，中间页保留原值 `42`。只解除中间页后，末页仍读回 `73`。 | 部分解除与重映射断言全部通过。中间页重新映射后读回 `0`。 | [部分解除与重映射断言](mmap_probe.rs#L19-L33) |
| 申请 64 MiB 后在同一地址申请 4 KiB，再换不同页表区域循环申请并释放 32 次 1 MiB | 大申请失败且起始地址没有残留映射，小申请成功。每轮解除后原地址均无法读出字节。 | 回滚断言通过，32 轮全部通过，累计申请并释放 32 MiB。 | [回滚和循环断言](mmap_probe.rs#L35-L51) |

### 运行与复跑

| 项目 | 内容 |
| --- | --- |
| 测试环境 | Windows 上的 Docker Desktop，Debian 12.15 容器，Rust/Cargo 1.100.1，目标 `riscv64gc-unknown-none-elf`，QEMU 7.2.22，用户程序 0.4.10，检查器 0.4.8 |
| 基线与源码 | `tg-rcore-tutorial` 提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。本目录的实现快照取自项目提交 `94d1b60`，两阶段探针对应原项目提交 `be6d90e`、`4f044b5`。 |
| 执行目录 | 从仓库根目录启动两个独立容器，章内测试在 `/baseline/tg-rcore-tutorial-ch4` 执行。trace 阶段的临时测试映射留在该阶段的容器内。 |
| 章内命令 | [trace 脚本](verify-trace.sh) 先执行 `bash test.sh base`，再用 `cargo run --features exercise` 运行权限探针并检查标记。[mmap 脚本](verify-mmap.sh) 依次运行 `bash test.sh exercise`、`bash test.sh base` 和加入回收探针后的 `bash test.sh exercise`。 |
| 本次结论 | 44/44 条输出规则和 203/203 条补充断言通过。trace 脚本还确认原有追踪样例和权限探针的完成标记均出现。 |

并行首轮的 trace 基础回归为 5/6，缺少 `sbrk` 通过标记。上表取自后续使用相同镜像和源码的串行独立容器复跑。 [基础测试入口](verify-trace.sh#L15)

若需准备镜像，从仓库根目录执行。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch3-verification:local Environment-deployment/Verification
```

本次沿用 CH3 的基础验证镜像，以下命令从仓库根目录执行。源码以只读方式挂载，脚本产生的输出随容器退出清理。

```powershell
$ch4 = (Resolve-Path 'Experiments/CH4').Path
foreach ($phase in @('trace', 'mmap')) {
    $run = 'set -e; cat /etc/debian_version; cargo -V; tg-rcore-tutorial-checker --version; mkdir -p /results; cp -r /experiment/src /experiment/{0}_probe.rs /results/; bash /experiment/verify-{0}.sh' -f $phase
    docker run --rm --mount "type=bind,source=$ch4,target=/experiment,readonly" proj20-ch3-verification:local bash -c $run
    if ($LASTEXITCODE -ne 0) { throw "CH4 $phase verification failed (exit $LASTEXITCODE)" }
}
```

## 学习收获

- 我能跟着一次 `trace` 找到当前进程，从虚拟页号和页内偏移追到返回的指针。我也能根据页表权限预测一次读写应该返回字节值、`0` 还是 `-1`。 [`trace` 实现](src/main.rs#L574-L600)
- 我能算出 `2 × 4096 + 1` 会覆盖三页，再用 `trace` 区分中间页已解除、相邻页仍保持原值、重新分配的页被清零三种情况。 [部分解除和重映射断言](mmap_probe.rs#L19-L33)

## 教学对照实验附录

下图展示配套教学方案如何把学生的预测转成可执行测例，再用运行证据比较学生实现与参考内核。 [CH4 AI 对照实验教学改进任务](ch4-AI对照实验教学改进任务.md)

![教学对照实验流程，从学生预测到关闭提示后完成新题](assets/ch4-flow/implementation-flow.png)
