# CH3 `sys_trace`

基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。

## 实现

任务控制块为 CH3 支持的五个系统调用各保存一个计数。系统调用进入分发器时先记账，再处理请求，因此查询 `sys_trace` 次数时包含本次调用。每个任务初始化时单独清零。

`sys_trace` 由当前任务的控制块直接处理。单字节读写限于本任务的应用加载区或用户栈，写入值取低 8 位。非法请求和越界地址返回 `-1`，查询未调用过的编号返回 `0`。

- [练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch3/exercise.md)
- [任务控制块与实现](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch3/src/task.rs)
- [环境与复跑说明](../../Environment-deployment/Verification/README.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，章节测试使用本目录的源码副本。

## 复跑

启动 Docker 的 Linux 容器引擎，从项目根目录执行以下 PowerShell 命令。验证镜像使用 Rust/Cargo 1.100.1、QEMU 7.2.22、用户程序 0.4.10、检查器 0.4.8。验证脚本把本目录保存的两个 CH3 源文件复制到镜像内的固定基线，并把完整输出写回本目录。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch3-verification:local Environment-deployment/Verification
$chapter = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch3').Path
$results = (Resolve-Path 'Experiments/CH3').Path
docker run --rm --mount "type=bind,source=$chapter,target=/changes,readonly" --mount "type=bind,source=$results,target=/results" proj20-ch3-verification:local bash /results/verify.sh
```

## 验收结果

| 检查 | 结果 | 日志 |
| --- | --- | --- |
| 官方练习 | 7/7 | [exercise.log](exercise.log) |
| 官方基础回归 | 4/4 | [base.log](base.log) |
| 补充验证 | 官方练习 7/7，另验证非法请求、空地址、未知系统调用编号、任务独立计数、低 8 位截断、相邻字节不变 | [edge.log](edge.log) |

补充验证使用容器内重新构建的用户程序。两个任务各自检查调用次数，其中一个执行非法请求后再次查询，确认这些请求也计入自身的 `sys_trace` 次数。
