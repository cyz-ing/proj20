# CH4-A `sys_trace`

## 实现

CH4 已使用 Sv39 页表。`trace` 先验证虚拟地址的格式，再通过当前进程的页表翻译单字节地址。读取要求 `U`、`R`、`V`，写入要求 `U`、`W`、`V`。写入值取低 8 位。非法请求和权限检查失败均返回 `-1`。

每个进程保存自己的系统调用计数。分发前先记录这次调用，因此查询 `sys_trace` 自身时包含本次查询。实验基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。 [练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4/exercise.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处包含当前完整 CH4 源码，因此也包含后续 CH4-B 的实现。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，章节测试使用本目录的源码副本。

- [trace 系统调用](src/tg-rcore-tutorial-ch4/src/main.rs)
- [进程与系统调用计数](src/tg-rcore-tutorial-ch4/src/process.rs)

## 复跑

启动 Docker 的 Linux 容器引擎，在仓库根目录运行。镜像使用 Rust 1.100.1、QEMU 7.2.22、用户程序 0.4.10 和检查器 0.4.8。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch4-a-verification:local Environment-deployment/Verification
$chapter = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4').Path
$results = (Resolve-Path 'Experiments/CH4-A').Path
docker run --rm --mount "type=bind,source=$chapter,target=/changes,readonly" --mount "type=bind,source=$results,target=/results" proj20-ch4-a-verification:local bash /results/verify.sh
```

## 验收

- **基础回归 6/6 通过**。运行 CH4 官方 `bash test.sh base`。 [base.log](base.log)
- **专项回归通过**。在 CH4 内核中运行原版 `ch3_trace`，检查单字节读写和系统调用计数。 [trace.log](trace.log)
- **CH4-A 权限与计数检查通过**。覆盖只读、仅执行、仅内核可访问、未映射和非规范地址，以及非法请求、每个进程独立计数和低 8 位写入。专项脚本在临时容器里为权限检查布置测试页。 [专项用例](trace_probe.rs) · [trace.log](trace.log)

依赖 `mmap/munmap` 的官方 CH4 练习用例安排在 CH4-B 执行。
