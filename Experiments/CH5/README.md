# CH5 进程创建、匿名映射与 Stride 调度

本实验在 `tg-rcore-tutorial-ch5` 的 `main.rs`、`process.rs` 和 `processor.rs` 中实现 `spawn`、`set_priority` 与 Stride 调度，并把 CH4 的匿名映射和页回收接入进程地址空间。2026 年 12 月 8 日在 Debian 12 容器内用 Rust 1.100.1 构建 RISC-V 64 内核，运行 QEMU 7.2.22。官方练习和基础回归分别通过 17/17、14/14 条规则，换入专项程序后再次通过 17/17 条练习规则和 25/25 次专项断言。

## 实验目标与核心原理

我把这章拆成三个问题。程序名怎样从用户地址读出来，进程退出后独立分配的页怎样归还，多个就绪进程按什么顺序运行。 [课程练习规范](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch5/exercise.md)

| 要解决的问题 | 操作系统概念与 Rust 实现 | 代码位置与行为 |
| --- | --- | --- |
| 直接启动指定程序 | 内核用父进程的 Sv39 页表逐字节翻译用户程序名。翻译结果用 `Option` 表示，读出的字节先放进 `Vec<u8>`，再按 UTF-8 解释。 | [`spawn`](src/main.rs#L660-L702) · [`from_elf`](src/process.rs#L132-L164)。从内置应用表取出 ELF，创建并登记子进程，成功返回 PID，参数或加载失败时返回 `-1`。 |
| 管理进程自己的页 | `Process` 持有自己的地址空间。`fork` 逐页复制，`exec` 用 `mem::replace` 取出旧地址空间，删除进程时将整个 `Process` 交给 `release(self)`。 | [复制与替换](src/process.rs#L67-L120) · [按页映射与撤销](src/process.rs#L262-L308) · [回收入口](src/processor.rs#L91-L97)。子进程可以改写和解除自己的映射，父进程保留原映射。 |
| 按优先级选择就绪进程 | `VecDeque` 记录入队顺序，调度器在队列中选择累计步数最小的进程。每次选中后，以 `u128` 累加整数步长 `2^63 / priority`。 | [优先级初值](src/process.rs#L155-L163) · [`set_priority`](src/main.rs#L727-L734) · [`fetch`](src/processor.rs#L101-L119)。初始步数是 0、优先级是 16。同值时选先入队者，优先级低于 2 时返回 `-1`。 |

## 实现过程

1. **按用户页读取程序名。** 用户地址连续时，背后的物理页仍可能分开。我沿着 `spawn` 看它怎样先用 `checked_add` 算读取范围，再逐字节检查地址和用户读权限。专项程序把 `ch5_exit0` 跨两页写入，子进程正常退出。解除第二页的映射后，同一地址上的请求返回 `-1`。 [程序名读取](src/main.rs#L664-L694) · [跨页用例](process_probe.rs#L28-L48)
2. **补齐地址空间回收。** 早期批量 `spawn` 曾耗尽内核堆。进程从表中移除时释放其拥有的页和页表，`exec` 替换、ELF 加载失败和 `fork` 复制失败也接到同一回收流程。匿名映射分配到一半失败时会撤销本次已建的映射。本次批量 `ch5_spawn0` 和基础 `fork` 测例通过。 [退出时释放](src/processor.rs#L91-L97) · [回收地址空间](src/process.rs#L228-L239) · [映射回滚](src/process.rs#L278-L287)
3. **用最小累计步数选进程。** 优先级越高，每次被选中时增加的步长越小。我检查了合法优先级的上界。`2^63` 大于 RISC-V 64 上的 `isize::MAX`，所以最大优先级也能得到至少为 1 的步长。专项程序检查了 `isize::MAX` 可以设置，`-10`、`0`、`1` 被拒绝。 [步长计算](src/processor.rs#L107-L119) · [优先级断言](process_probe.rs#L20-L26)

## AI 协作

调度决策由内核的 `fetch` 完成。这轮我请 Codex 帮我选择能检验调度分配的指标，它建议按优先级归一化运行计数。我对照代码确认，每次选中进程都会给累计步数加上 `2^63 / priority`，所以优先级越高，累计步数上升越慢，在相同计时设置和循环负载下通常能运行更多次。我还核对了测例本身就输出 `count / prio`，因此用同一轮的整数商比较各进程，并通过退出码确认测例正常完成。 [步长计算](src/processor.rs#L107-L119) · [测例的负载与计数](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-user/src/bin/ch5_stride0.rs#L16-L47) · [退出状态检查](verify.sh#L13-L17)

## 测试与结果

### QEMU 测试总览

```mermaid
flowchart LR
    A["应用 CH5 与共享组件源码<br/>Cargo 构建并启动 QEMU"] --> B["官方练习<br/>17/17 条规则通过"]
    B --> C["基础回归<br/>14/14 条规则通过"]
    C --> D["换入进程专项程序后复跑<br/>17/17 条规则通过<br/>25/25 次专项断言通过"]
```

| 测试项目 | 测试范围 | 统计单位 | 执行 | 通过 | 失败 | 对应代码 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| 官方练习 | CH5 的 `spawn`、`wait`、优先级，以及课程规定的前章匿名映射等回归 | 输出规则 | 17 | 17 | 0 | [进程系统调用](src/main.rs#L628-L702) · [优先级](src/main.rs#L727-L734) · [映射](src/process.rs#L261-L308) |
| 基础回归 | 用户程序启动、让出、`sbrk`、进程退出与 `fork` | 输出规则 | 14 | 14 | 0 | [`fork`](src/main.rs#L581-L599) · [`sbrk`](src/main.rs#L704-L716) · [就绪调度](src/processor.rs#L100-L119) |
| 换入专项程序后复跑练习 | 用专项程序替换 `ch5_setprio`，沿用官方练习的输出规则 | 输出规则 | 17 | 17 | 0 | [替换和复跑](verify.sh#L19-L25) |
| 优先级设置与边界 | 设置 `10`、`isize::MAX`，拒绝 `-10`、`0`、`1`，最后恢复 `16` | Rust 断言执行次数 | 6 | 6 | 0 | [优先级断言](process_probe.rs#L20-L26) · [`set_priority`](src/main.rs#L727-L734) |
| 跨页 `spawn` 与失败路径 | 跨页读取程序名、取得子进程退出状态，拒绝无效输入，检查重映射清零 | Rust 断言执行次数 | 12 | 12 | 0 | [跨页与重映射断言](process_probe.rs#L28-L48) · [程序名读取](src/main.rs#L664-L701) |
| 父子地址空间隔离 | 子进程改写后解除映射，父进程确认退出状态、读回原值并解除自身映射 | Rust 断言执行次数 | 7 | 7 | 0 | [父子进程断言](process_probe.rs#L50-L62) · [逐页复制](src/process.rs#L108-L120) |

官方练习和换入专项程序后的练习中，`ch5_stride` 均以 0 退出。官方练习一轮里，优先级 5、6、7、8、9、10 的「运行计数 ÷ 优先级」整数商依次为 134880、134933、134971、135000、135066、135160。最大值与最小值相差 280，约为最小值的 0.21%。 [Stride 测例](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-user/src/bin/ch5_stride0.rs#L21-L47)

### 关键用例

断言按实际执行次数统计。优先级循环检查三个非法值，`fork` 返回后的第一条断言由父、子进程各执行一次。父进程通过 `waitpid` 核对了子进程在通过自身断言后返回的状态 `7`，最后由脚本确认完成标记。 [专项程序](process_probe.rs#L20-L65) · [验证脚本](verify.sh#L19-L25)

| 输入 | 预期结果 | 本次结果 | 验证位置 |
| --- | --- | --- | --- |
| 从第一页倒数第 4 个字节开始写入 `ch5_exit0`，再解除第二页的映射 | 第一次 `spawn` 得到正 PID，`waitpid` 返回该 PID 和退出状态 `66778`。解除映射后再次调用返回 `-1`。 | 断言均通过。不存在的应用、溢出地址、非规范地址和无效 UTF-8 也都返回 `-1`。 | [跨页与非法输入](process_probe.rs#L28-L48) · [逐字节翻译](src/main.rs#L664-L701) |
| 重映射第二页，随后让子进程改写首字节并撤销自己的第一页 | 重映射页的首字节为 `0`。子进程退出状态为 `7`，父进程仍可从第一页读到 `0xff`。 | 重映射、父子隔离和父进程最终撤销映射的断言均通过。 | [父子映射断言](process_probe.rs#L42-L62) · [逐页复制](src/process.rs#L108-L120) |

### 运行与复跑

| 项目 | 内容 |
| --- | --- |
| 测试环境 | Windows 上的 Docker Desktop，Debian 12.15 容器，Rust/Cargo 1.100.1，目标 `riscv64gc-unknown-none-elf`，QEMU 7.2.22，用户程序 0.4.10，检查器 0.4.8 |
| 基线 | `tg-rcore-tutorial` 提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。用本章 [src](src/) 中的内核文件与 `tg-rcore-tutorial-kernel-alloc`、`tg-rcore-tutorial-kernel-vm` 源码覆盖基线中的对应文件。 |
| 执行目录 | 从仓库根目录启动容器，脚本进入容器的 `/baseline/tg-rcore-tutorial-ch5` |
| 章内命令 | 依次运行 `bash test.sh exercise`、`bash test.sh base`，以及换入专项程序后的 `bash test.sh exercise` |
| 本次结论 | 三轮共检查 48 条输出规则，通过 48 条。进程专项共执行 25 次断言，通过 25 次。 |

首次准备镜像时，从仓库根目录执行以下命令。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch3-verification:local Environment-deployment/Verification
```

本次在仓库根目录执行了下面的 PowerShell 命令。源码目录只读挂载，临时测试输出随容器清理。 [验证脚本](verify.sh)

```powershell
$ch5 = (Resolve-Path 'Experiments/CH5').Path
$run = 'set -e; cat /etc/debian_version; cargo -V; tg-rcore-tutorial-checker --version; mkdir -p /results; cp -r /experiment/src /experiment/process_probe.rs /results/; rc=0; bash /experiment/verify.sh >/tmp/ch5-rerun.out 2>&1 || rc=$?; cat /tmp/ch5-rerun.out; exit "$rc"'
docker run --rm --mount "type=bind,source=$ch5,target=/experiment,readonly" proj20-ch3-verification:local bash -c $run
```

## 学习收获

- 我能根据程序名起始地址和长度画出它跨过的页，指出 `spawn` 在哪一步发现第二页缺失，以及创建成功后 `waitpid` 从哪里取得退出状态。 [地址检查](src/main.rs#L664-L701) · [等待子进程](src/main.rs#L628-L651)
- 我能为给定优先级算出 Stride 步长，再按累计步数和入队顺序手算下一次调度。观察复跑结果时，我会用运行计数除以优先级，比较同一轮负载。 [调度选择](src/processor.rs#L100-L119)
- 我能用子进程解除映射、父进程读回原值的断言来检查 `fork` 后的地址空间隔离。 [专项用例](process_probe.rs#L50-L62)
