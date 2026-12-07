# CH4 本机复跑记录（2026-12-07）

## 环境与替换
- Docker Hub 在本机不可达（`registry-1.docker.io` 返回 000），改用等价原生工具链，版本对齐团队镜像：Rust 1.100.1、QEMU 6.2.0、checker 0.4.8、user 0.4.10、cargo-binutils 0.4.0。
- 用符号链接复现容器内路径，团队 `verify.sh` 原样执行，未改动脚本：
  - `/baseline` ← 上游 `d6330a6` 的 tarball（`df5c1b2ba213a253019f4661e06d642d25d21925d4325643cffb8463df44e4b7`），本地提交 `1c7c307`
  - `/changes` ← 仓库内团队改动目录
  - `/results` ← `Experiments/GAME/runs/<运行目录>`
- 文档里的 `docker build` / `docker run --mount` 直接替换为上面的目录与 `bash verify.sh`，其余参数不变。

## 运行顺序
1. CH4-B（先）：拷 6 个团队文件（main、process、kernel-alloc、kernel-vm 三处），跑 exercise + base + reclaim。
2. CH4-A（后）：在已打补丁的基线上再跑 base + trace 专项。

原因：CH4-A 的 `verify.sh` 只拷 `main.rs`/`process.rs`，而这两个文件引用了 CH4-B 才加入的 kernel-vm 接口，单独跑会编译失败（错误见 `20261207-ch4a/run-a.log` 首轮）。

## 结果
| 测试 | 结果 | 日志 |
|---|---|---|
| ch4 基础（CH4-B 流程） | 6/6 通过 | `runs/20261207-ch4b/base.log` |
| ch4 练习（CH4-B 流程） | 16/16 通过 | `runs/20261207-ch4b/exercise.log` |
| 匿名页回收专项 | `CH4-B release, rollback and remap passed` | `runs/20261207-ch4b/reclaim.log` |
| ch4 基础（CH4-A 流程） | 6/6 通过 | `runs/20261207-ch4a/base.log` |
| trace 权限与计数专项 | `Test trace OK!` / `CH4-A trace permissions and counters passed` | `runs/20261207-ch4a/trace.log` |

两次 `verify.sh` 退出码均为 0。

## 版本
```
rustc 1.100.1 / cargo 1.100.1
QEMU 6.2.0 (Debian 1:6.2+dfsg-2ubuntu6.30)
tg-rcore-tutorial-checker 0.4.8
/baseline 本地提交 1c7c307（上游 d6330a6 的 tarball）
```

## 已知差异
- 本机 QEMU 6.2.0 低于团队镜像的 7.2.22，测试行为一致，未改动基线。
- `test.sh` 原文件为 CRLF，Ubuntu 下无法直接执行，已在 `/baseline` 内转换为 LF（仅工作区，不影响上游内容）。
- 团队原始 `Experiments/CH4-A`、`CH4-B` 日志未改动，本次结果全部写入 `runs/` 新目录。
