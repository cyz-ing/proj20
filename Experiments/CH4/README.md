# CH4 虚拟地址翻译与匿名映射

## 实现

CH4 在 Sv39 页表基础上完成两组练习。

### 阶段一：`sys_trace`

`trace` 先验证虚拟地址格式，再通过当前进程的页表翻译单字节地址。读取要求 `U`、`R`、`V`，写入要求 `U`、`W`、`V`。写入值取低 8 位，非法请求和权限检查失败均返回 `-1`。

每个进程保存自己的系统调用计数。分发前先记录这次调用，因此查询 `sys_trace` 自身时包含本次查询。

### 阶段二：`mmap` 与 `munmap`

`mmap` 检查起始地址对齐、Sv39 地址范围、保护位和映射重叠，再按页向上取整，逐页建立清零的用户映射。有效参数下，零长度操作直接返回成功。分配失败时撤销本次已建立的映射并归还相应页。

`munmap` 先确认范围内每一页都存在且对用户可见，再清除页表项并刷新 TLB。独立分配的匿名数据页和空的下级页表会归还分配器。

## 基线与源码快照

实验基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。

本目录源码取自 CH4 第二阶段完成时的项目提交 `94d1b60`，没有混入后续章节对共享虚存组件的修改。源码是覆盖到固定基线上的实现快照，构建配置和其余依赖由验证镜像提供。

- [CH4 主程序](src/main.rs)
- [进程与地址空间](src/process.rs)
- [内核分配器](src/tg-rcore-tutorial-kernel-alloc/lib.rs)
- [虚存组件入口](src/tg-rcore-tutorial-kernel-vm/lib.rs)
- [页表映射](src/tg-rcore-tutorial-kernel-vm/space/mapper.rs)
- [地址空间与回收](src/tg-rcore-tutorial-kernel-vm/space/mod.rs)

## 阶段留痕

| 阶段 | 源码实现提交 | 验证材料提交 |
| --- | --- | --- |
| `sys_trace` | `3e1b815` | `be6d90e` |
| `mmap/munmap` | `94d1b60` | `4f044b5` |

日志和探针输出中保留的 `CH4-A`、`CH4-B` 是合并前两个阶段的名称，用于对应原有验证记录。

## 验证脚本

- [trace 验证](verify-trace.sh)：复制 CH4 源码，运行基础回归，并执行地址权限和进程计数专项。
- [mmap 验证](verify-mmap.sh)：复制 CH4 源码，运行完整官方练习、基础回归和匿名页回收专项。
- [trace 探针](trace_probe.rs)
- [mmap 探针](mmap_probe.rs)

## 复跑

启动 Docker 的 Linux 容器引擎，在仓库根目录分别运行两个验证阶段。每个阶段使用独立容器，避免 trace 脚本临时注入的测试映射影响 mmap 测试。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch4-verification:local Environment-deployment/Verification
$results = (Resolve-Path 'Experiments/CH4').Path
docker run --rm --mount "type=bind,source=$results,target=/results" proj20-ch4-verification:local bash /results/verify-trace.sh
docker run --rm --mount "type=bind,source=$results,target=/results" proj20-ch4-verification:local bash /results/verify-mmap.sh
```

## 验收结果

| 检查 | 结果 | 日志 |
| --- | --- | --- |
| trace 阶段基础回归 | 6/6 | [trace-base.log](trace-base.log) |
| trace 地址权限与计数专项 | 通过 | [trace.log](trace.log) |
| CH4 官方完整练习 | 16/16 | [exercise.log](exercise.log) |
| CH4 基础回归 | 6/6 | [base.log](base.log) |
| 匿名页回收、回滚与再次映射专项 | 通过 | [reclaim.log](reclaim.log) |

trace 专项覆盖只读、仅执行、仅内核可访问、未映射和非规范地址，以及非法请求、每个进程独立计数和低 8 位写入。mmap 专项覆盖部分解除映射、跨空洞拒绝、失败后无残留、再次映射清零和累计 32 MiB 的反复申请与释放。
