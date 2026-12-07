# 五章基础实验 QA

本轮在项目合并提交 `291c97e` 的源码上复跑。容器使用参考平台 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`、Rust 1.100.1、QEMU 7.2.22、用户程序 0.4.10 和官方检查器 0.4.8。检查器分数统计输出规则，包含必须出现和禁止出现的模式。

## 源码副本

[src](src/) 保存 QA 涉及的章节与共享组件源码快照。QA 的 verify.sh 继续读取项目源码目录，以便验证当前工作区的实现。

## QEMU 系统测试

| 章节 | 官方练习 | 基础回归 | 既有专项证据 |
| --- | --- | --- | --- |
| CH3 | [7/7](ch3-exercise.log) | [4/4](ch3-base.log) | [计数、非法请求和低 8 位写入](../CH3/README.md) |
| CH4 | [16/16](ch4-exercise.log) | [6/6](ch4-base.log) | [页表权限](../CH4-A/README.md)、[匿名页回收](../CH4-B/README.md) |
| CH5 | [17/17](ch5-exercise.log) | [14/14](ch5-base.log) | [跨页 spawn、fork 隔离和 Stride](../CH5/README.md) |
| CH6 | [33/33](ch6-exercise.log) | [15/15](ch6-base.log) | [链接生命周期、跨页 fstat 和 CH5 调度回归](../CH6/README.md) |
| CH8 | [25/25](ch8-exercise.log) | [22/22](ch8-base.log) | [CH1–CH7 基础回归和死锁检测](../CH8/README.md) |

## Rust 组件测试

| 变更组件 | 复查结果 | 证据 |
| --- | --- | --- |
| `tg-rcore-tutorial-kernel-vm` | 2/2。验证物理页和空页表回收、低级页表分配失败回滚、根页表分配失败 | [测试源码](vm_pages.rs) · [日志](kernel-vm.log) |
| `tg-rcore-tutorial-kernel-alloc` | CH4 QEMU 探针通过。实际分配器耗尽时映射返回失败，撤销部分分配后可重新映射。该 crate 安装全局内核分配器，测试在完成内核堆初始化后运行。 | [探针](../CH4-B/mmap_probe.rs) · [日志](allocator.log) |
| `tg-rcore-tutorial-easy-fs` | 1/1。验证最后一个句柄关闭后，原 inode、数据块和间接索引块可重新分配 | [测试源码](../CH6/easy_fs_links.rs) · [日志](easy-fs.log) |
| CH8 死锁检测模块 | 3/3。通过宿主测试加载原模块，覆盖等待环、许可转交和多许可安全序列 | [测试源码](../CH8/detection_tests.rs) · [日志](deadlock.log) |

CH3、CH4、CH5、CH6、CH8 的裸机内核入口由上表中的 QEMU 测试覆盖。CH5 和 CH6 的前章回归按各章既定测试入口执行。

## 失败用例复查

| 现象或用例 | 定位 | 本轮复查 |
| --- | --- | --- |
| CH5 初次开发时，批量 `ch5_spawn0` 执行期间耗尽内核堆 | 原 `Sv39Manager::allocate` 的分配断言。正常退出后，旧流程未归还进程的 ELF、栈和页表。现由 `ProcManager::delete` 调用 `Process::release`，带动 `release_space` 回收。 | `Test spawn0 OK!`、`ch5 Usertests passed!` 均出现。 [日志](ch5-exercise.log) |
| CH4 分配不足和部分映射回滚 | `Process::map_anonymous` → `AddressSpace::try_map_page` → `unmap_and_reclaim` | 64 MiB 请求触发预期失败，原地址可再次映射。重复申请与释放检查通过。 [日志](allocator.log) |
| `ch4_mmap1`、`ch4_mmap2` 的页故障 | `mmap` 权限安装后，用户态分别写入只读页、读取 RISC-V 保留的只写页，触发 `StorePageFault` 和 `LoadPageFault`。 | 两个故障均为测例预期，检查器未发现失败标记。 [日志](ch4-exercise.log) |
| CH3 最初的补充测试没有重建临时用户程序 | 验证脚本的用户程序构建缓存。现为补充测试指定独立的 `TG_USER_DIR`。 | 原补充验收保存了两条通过标记，本轮官方 CH3 练习再次通过。 [补充日志](../CH3/edge.log) · [本轮日志](ch3-exercise.log) |

本轮无未通过的用例。

## 复跑

在仓库根目录用 PowerShell 执行。每项使用独立容器，日志写入本目录。最后一项运行宿主侧 Rust 组件测试，CH4 入口另含分配器耗尽回归。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-qa:local Environment-deployment/Verification
$repo = (Get-Location).Path
$results = (Resolve-Path 'Experiments/QA').Path
foreach ($check in @('3', '4', '5', '6', '8', 'components')) {
    docker run --rm --mount "type=bind,source=$repo,target=/repo,readonly" --mount "type=bind,source=$results,target=/results" proj20-qa:local bash /results/verify.sh $check
    if ($LASTEXITCODE -ne 0) { throw "QA check $check failed; see Experiments/QA" }
}
```
