# CH6 硬链接与文件状态

## 实现

- `linkat` 在根目录添加一个指向原 inode 的目录项。同名、目标已存在或源文件不存在时返回 `-1`。
- `unlinkat` 删除一个目录项，并将空位留给后续创建。最后一个名字解除后，已打开的文件描述符继续访问原数据。最后一个句柄关闭后，easy-fs 回收 inode、数据块和索引块。
- `fstat` 从文件描述符获取 inode 编号、文件类型和当前链接数，设备号为 0。链接数通过目录项计算，沿用现有磁盘格式。路径和 `Stat` 缓冲区支持跨页，内核在读写前验证用户权限。

为满足前章回归，CH6 同时接入了 `mmap/munmap`、进程资源回收、Stride、`set_priority` 和从磁盘加载 ELF 的 `spawn`。 [CH6 练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch6/exercise.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，章节测试使用本目录的源码副本。

- [硬链接与文件状态系统调用](src/tg-rcore-tutorial-ch6/src/main.rs)
- [文件系统接口](src/tg-rcore-tutorial-ch6/src/fs.rs)
- [easy-fs 目录项与 inode](src/tg-rcore-tutorial-easy-fs/src/vfs.rs)

## 复跑

在 Docker 的 Linux 容器模式下，从仓库根目录执行。验证镜像固定参考提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，使用 Rust 1.100.1、QEMU 7.2.22、用户程序 0.4.10 和检查器 0.4.8。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch6-verification:local Environment-deployment/Verification
$baseline = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial').Path
$results = (Resolve-Path 'Experiments/CH6').Path
docker run --rm --mount "type=bind,source=$baseline,target=/changes,readonly" --mount "type=bind,source=$results,target=/results" proj20-ch6-verification:local bash /results/verify.sh
```

## 验收

| 检查 | 覆盖范围 | 日志 |
| --- | --- | --- |
| 官方练习 33/33 通过 | 继承的映射和进程测例，以及 `fstat`、硬链接和批量打开与解除链接 | [exercise.log](exercise.log) |
| 官方基础回归 15/15 通过 | 进程管理和文件读写 | [base.log](base.log) |
| QEMU 专项通过 | 跨页路径、跨页 `fstat`、写入失败时保持缓冲区原值、最后一个链接删除后仍可通过打开的文件描述符读取、CH5 优先级与 Stride | [links.log](links.log) · [专项源码](link_probe.rs) |
| easy-fs 组件测试 1/1 通过 | 最后关闭后可重新分配原 inode、32 个数据块和一级间接索引块，重新打开文件系统后仍可通过两个名字访问同一 inode | [easy-fs.log](easy-fs.log) · [测试源码](easy_fs_links.rs) |
