# CH5 进程创建、匿名映射与 Stride 调度

## 实现

- `spawn` 从当前进程可读的用户页逐字节读取程序名，支持跨页。通过内置应用表找到 ELF 后直接加载子进程，并登记父子关系，父进程可通过 `wait/waitpid` 取得退出状态。
- Stride 调度每次选择累计 stride 最小的就绪进程，同值时按入队顺序。初始 stride 为 0，优先级为 16。每次调度增加 `2^63 / priority`，以 `u128` 累计。设置优先级时，低于 2 的值返回 `-1`。
- `mmap/munmap` 使用 CH4 的页级映射、失败回滚和回收机制。CH5 的 ELF、栈和堆也使用独立物理页。批量创建曾耗尽内核堆，补齐退出、`exec` 替换和构建失败时的回收后，原有批量 `spawn` 与 `fork` 回归通过。

实验基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，沿用 CH4-B 的虚存实现。按课程要求，CH5 的前章回归排除 CH3、CH4 的 `trace` 系统调用用例。 [CH5 练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch5/exercise.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，章节测试使用本目录的源码副本。

- [spawn 与优先级系统调用](src/tg-rcore-tutorial-ch5/src/main.rs)
- [进程与地址空间](src/tg-rcore-tutorial-ch5/src/process.rs)
- [Stride 调度](src/tg-rcore-tutorial-ch5/src/processor.rs)

## 复跑

启动 Docker 的 Linux 容器引擎，在仓库根目录运行。镜像使用 Rust 1.100.1、QEMU 7.2.22、用户程序 0.4.10 和检查器 0.4.8。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch5-verification:local Environment-deployment/Verification
$baseline = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial').Path
$results = (Resolve-Path 'Experiments/CH5').Path
docker run --rm --mount "type=bind,source=$baseline,target=/changes,readonly" --mount "type=bind,source=$results,target=/results" proj20-ch5-verification:local bash /results/verify.sh
```

## 验收

| 检查 | 结果 | 日志 |
| --- | --- | --- |
| 官方练习与规定的 CH4 回归 | 17/17 通过。官方 `ch5_stride` 退出码为 0 | [exercise.log](exercise.log) |
| 官方基础回归 | 14/14 通过 | [base.log](base.log) |
| CH5 专项 | 通过。覆盖跨页程序名、无效地址、无效 UTF-8、子进程退出状态、fork 后映射隔离和重新映射清零 | [process.log](process.log) · [专项源码](process_probe.rs) |

官方 Stride 工作负载中，优先级 5 到 10 的运行计数除以优先级后约为 14.5 万，符合该次运行的预期分配比例。QEMU 的绝对计数会随主机负载变化。 [Stride 输出](exercise.log)
