# CH4-B 匿名映射

## 实现

`mmap` 检查起始地址对齐、Sv39 地址范围、保护位和映射重叠，再按页向上取整，逐页建立清零的用户映射。有效参数下，零长度操作直接返回成功。分配失败时撤销本次已建立的映射并归还相应页。官方练习中的只写组合会建立对应页表项，用户态实际访问时由 RISC-V 产生页故障。

`munmap` 先确认范围内每一页都存在且对用户可见，再清除页表项并刷新 TLB。独立分配的匿名数据页和空的下级页表会归还分配器。ELF 和用户栈等原有映射沿用加载时的物理内存所有权。

基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，包含此前的 CH4-A 实现。 [CH4 练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch4/exercise.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，章节测试使用本目录的源码副本。

- [匿名映射系统调用](src/tg-rcore-tutorial-ch4/src/main.rs)
- [进程地址空间操作](src/tg-rcore-tutorial-ch4/src/process.rs)
- [虚存映射与回收](src/tg-rcore-tutorial-kernel-vm/src/space/mod.rs)
- [内核分配器](src/tg-rcore-tutorial-kernel-alloc/src/lib.rs)

## 复跑

启动 Docker 的 Linux 容器引擎，在仓库根目录运行。镜像使用 Rust 1.100.1、QEMU 7.2.22、用户程序 0.4.10 和检查器 0.4.8。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch4-b-verification:local Environment-deployment/Verification
$baseline = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial').Path
$results = (Resolve-Path 'Experiments/CH4-B').Path
docker run --rm --mount "type=bind,source=$baseline,target=/changes,readonly" --mount "type=bind,source=$results,target=/results" proj20-ch4-b-verification:local bash /results/verify.sh
```

## 验收

| 检查 | 结果 | 日志 |
| --- | --- | --- |
| 官方全章练习 | 16/16 通过，含 CH4 `trace` | [exercise.log](exercise.log) |
| 官方基础回归 | 6/6 通过 | [base.log](base.log) |
| 匿名页回收专项 | 通过。覆盖部分解除映射、跨空洞拒绝、失败后无残留、再次映射清零和累计 32 MiB 的反复申请与释放 | [reclaim.log](reclaim.log) |

专项用例在临时容器内替换一项用户程序，其余官方练习继续运行。64 MiB 的映射触发内存不足，随后在同一地址成功映射，用于检查回滚。 [专项源码](mmap_probe.rs)
