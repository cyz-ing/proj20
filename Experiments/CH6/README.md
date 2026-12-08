# CH6 硬链接与文件状态

本章在 `tg-rcore-tutorial-ch6` 和 `easy-fs` 中实现 `linkat`、`unlinkat`、`fstat`。两个文件名可以指向同一个 inode。删除最后一个名字后，已有文件描述符仍可读取数据，最后一个打开引用释放时回收 inode 和存储块。2026 年 12 月 8 日在 Debian 12 容器内用 Rust 1.100.1 构建 RISC-V 64 内核并运行 QEMU 7.2.22。官方练习通过 33/33 条规则，基础回归通过 15/15 条规则，补充运行通过 33/33 条规则，硬链接探针的 25 条断言和 easy-fs 的 1 项集成测试全部通过。

## 实验目标与核心原理

我读这一章时先分清三样东西。文件名在目录项里，inode 记录文件元数据和数据块，文件描述符是进程文件表里的索引。弄清它们各自存在哪里，才能看懂为什么删掉名字以后，进程还能读原来的文件。 [课程练习规范](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch6/exercise.md)

| 要解决的问题 | 代码与行为 |
| --- | --- |
| 怎样让两个名字访问同一份数据 | 根目录的两个目录项可以保存相同的 inode 编号。 `linkat` 添加目录项，`unlinkat` 清空目录项并留下可复用的位置。`fstat` 通过文件描述符返回 inode 编号、类型和当前链接数，设备号为 `0`。 [系统调用](src/main.rs#L627-L665) · [目录项与状态](src/tg-rcore-tutorial-easy-fs/vfs.rs#L170-L240) |
| 怎样判断何时可以回收文件 | 句柄持有 `Arc<Inode>`，按 inode 编号查找的表保存 `Weak<Inode>`。目录项和强引用分别记录文件有几个名字、是否还有打开的句柄。 [打开 inode](src/tg-rcore-tutorial-easy-fs/vfs.rs#L69-L97) · [删除名字](src/tg-rcore-tutorial-easy-fs/vfs.rs#L192-L222) · [释放 inode](src/tg-rcore-tutorial-easy-fs/vfs.rs#L283-L315) |
| 怎样在系统调用中处理跨页的用户地址 | 路径逐字节查页表并检查可读权限。`fstat` 把跨页输出分成两段，确认两页都可写后才复制。 [读取路径与写回 Stat](src/main.rs#L461-L506) |

## 实现过程

1. **保持目录项和磁盘 inode 格式。** 我顺着 `FS.link` 看到新增的名字沿用源文件的 inode 编号，`metadata` 在查询时数根目录里仍指向该编号的有效目录项。同名、目标已存在或源文件不存在时，`linkat` 返回 `-1`。 [根目录接口](src/fs.rs#L85-L92) · [复用目录项槽位](src/tg-rcore-tutorial-easy-fs/vfs.rs#L125-L140) · [硬链接与计数](src/tg-rcore-tutorial-easy-fs/vfs.rs#L170-L240)
2. **在最后一次关闭时回收仍打开的文件。** 删除最后一个目录项时，如果还有打开的引用，就把 inode 编号记入待回收集合。最后一个强引用释放时，`Drop` 回收 inode、数据块和索引块。已经没有打开引用的文件在删除最后一个目录项时直接回收。 [解除链接](src/tg-rcore-tutorial-easy-fs/vfs.rs#L192-L222) · [回收与 Drop](src/tg-rcore-tutorial-easy-fs/vfs.rs#L283-L315)
3. **先验证整个跨页输出再写回。** 我对照 `write_stat` 的两次页表查询，确认第二页不可写时会在第一次复制之前返回，系统调用将这次失败转换成 `-1`。路径读取在页边界后也继续检查用户读权限。 [跨页处理](src/main.rs#L461-L506) · [fstat 返回路径](src/main.rs#L650-L665)

本章的验证快照同时接入了匿名映射、进程内存回收、Stride、`set_priority`，以及从磁盘加载 ELF 的 `spawn`，用于本章和前章测例。 [进程退出与地址空间回收](src/process.rs#L249-L268) · [映射](src/process.rs#L282-L342) · [spawn 与优先级](src/main.rs#L749-L797) · [调度实现](src/processor.rs#L79-L96)

## AI 协作

这轮我用 Codex 复核跨页写回的断言。对照 `write_stat` 和专项目标地址，它建议同时看返回值和首段的原值。我顺着代码核对了写入的顺序，再复跑 QEMU。`fstat` 在第二页解除映射后返回 `-1`，仍可写的第一页保留了事先写入的 `77`。 [写回顺序](src/main.rs#L488-L506) · [专项断言](link_probe.rs#L60-L68)

## 测试与结果

### QEMU 与 easy-fs 测试总览

```mermaid
flowchart LR
    A["应用 CH6 源码<br/>Cargo 构建并启动 QEMU"] --> B["官方练习<br/>33/33 条规则通过"]
    B --> C["基础回归<br/>15/15 条规则通过"]
    C --> D["加入硬链接探针和 CH5 调度用例后复跑<br/>33/33 条规则通过<br/>25/25 条硬链接断言与 2/2 项调度退出码检查通过"]
    D --> E["easy-fs 集成测试<br/>1/1 通过"]
```

| 测试项目 | 测试范围 | 统计单位 | 执行 | 通过 | 失败 | 对应代码 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| 官方练习 | 前章映射和进程创建，以及 `fstat`、硬链接、批量打开与解除链接 | 输出规则 | 33 | 33 | 0 | [映射与解除](src/main.rs#L828-L849) · [spawn](src/main.rs#L749-L784) · [文件系统调用](src/main.rs#L600-L665) |
| 基础回归 | 进程管理和普通文件读写 | 输出规则 | 15 | 15 | 0 | [文件读写](src/main.rs#L514-L594) · [进程调用](src/main.rs#L669-L731) |
| 加入专项和调度用例后复跑官方练习 | 复用官方检查器的练习规则 | 输出规则 | 33 | 33 | 0 | [替换用户程序并复跑](verify.sh#L18-L37) |
| QEMU 硬链接探针 | 非法链接、跨页路径与 `fstat`、删除链接后继续读 | Rust 断言 | 25 | 25 | 0 | [探针](link_probe.rs#L21-L69) |
| QEMU 调度补充回归 | `ch5_setprio`、`ch5_stride` 的进程退出码均为 0 | 进程退出码 | 2 | 2 | 0 | [退出码检查](verify.sh#L39-L40) · [Stride 调度](src/processor.rs#L79-L96) |
| easy-fs 集成测试 | 删除链接后的存活期、关闭后回收、重新打开文件系统 | Cargo 测试 | 1 | 1 | 0 | [硬链接集成测试](easy_fs_links.rs#L16-L77) |

### 关键用例

| 输入 | 预期结果 | 本次结果 | 验证位置 |
| --- | --- | --- | --- |
| 别名横跨两个 4 KiB 页，`Stat` 从第一页末尾前 16 字节起写。随后解除第二页映射，首字节先置为 `77`。 | 两页可用时能打开别名并写回状态，两个描述符的 inode 编号相同，`nlink = 2`。解除第二页映射后返回 `-1`，首字节保持 `77`。 | 相关断言通过，两页可用时写回成功，解除第二页后返回 `-1` 且首字节仍为 `77`。 | [跨页路径和状态](link_probe.rs#L29-L48) · [跨页写回失败](link_probe.rs#L60-L68) |
| 写入 `data` 后建立别名，保留打开的文件描述符，删除两个名字。 | 通过别名重新打开返回 `-1`，原描述符的 `fstat` 得到 `nlink = 0`，读回 `data`。 | 相关断言通过，原描述符读回 4 字节 `data`。 | [删除名字后的读取](link_probe.rs#L50-L58) |
| 在内存块设备上写入 32 个数据块，经两个名字打开后依次删除目录项和释放句柄。 | 最后一个引用释放后可重新分配原 inode 编号、32 个数据块和 1 个间接索引块。重新打开文件系统后别名仍指向同一编号。 | 两个名字对应同一个 `Arc<Inode>`。回收后的 33 个块编号和预期一致，重新打开后测得 `nlink = 2`。 | [块编号与 inode](easy_fs_links.rs#L18-L65) · [重开文件系统](easy_fs_links.rs#L70-L77) |

### 运行与复跑

| 项目 | 内容 |
| --- | --- |
| 测试环境 | Windows 上的 Docker Desktop，Debian 12.15 容器，Rust/Cargo 1.100.1，目标 `riscv64gc-unknown-none-elf`，QEMU 7.2.22，用户程序 0.4.10，检查器 0.4.8 |
| 基线 | `tg-rcore-tutorial` 提交 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。脚本用本章快照覆盖内核和 easy-fs、kernel-alloc、kernel-vm 的对应文件。 [覆盖位置](verify.sh#L4-L11) |
| 执行目录 | 从仓库根目录启动容器。QEMU 入口在 `/baseline/tg-rcore-tutorial-ch6`，easy-fs 测试从 `/baseline` 启动。 |
| 章内命令 | 先执行 `bash test.sh exercise` 和 `bash test.sh base`，替换一个用户程序并加入调度测例后再执行 `bash test.sh exercise`。最后执行 `cargo test --manifest-path /baseline/tg-rcore-tutorial-easy-fs/Cargo.toml --test hard_links`。 |
| 本次结论 | 三轮共检查 81 条输出规则，通过 81 条。探针 25 条断言、2 个调度进程的退出码检查和 1 项 easy-fs 集成测试全部通过。 |

首次准备镜像时，从仓库根目录执行下面两条命令。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch3-verification:local Environment-deployment/Verification
```

本次复跑从仓库根目录执行下列 PowerShell 命令。章节目录以只读方式挂载，脚本的运行输出保存在一次性容器内。 [验证脚本](verify.sh)

```powershell
$ch6 = (Resolve-Path 'Experiments/CH6').Path
$run = 'set -e; cat /etc/debian_version; cargo -V; tg-rcore-tutorial-checker --version; mkdir -p /results; cp -r /experiment/src /experiment/link_probe.rs /experiment/easy_fs_links.rs /results/; bash /experiment/verify.sh'
docker run --rm --mount "type=bind,source=$ch6,target=/experiment,readonly" proj20-ch3-verification:local bash -c $run
```

## 学习收获

- 我能沿着 `linkat` 找到根目录里新增的目录项，并解释删去两个名字后，为什么 `nlink` 可以为零、已有的文件描述符仍能读。
- 我能跟着跨页 `fstat` 测例找到两次页表检查的位置，并指出哪条断言验证失败前没有写入第一页。 [失败路径断言](link_probe.rs#L60-L64)
