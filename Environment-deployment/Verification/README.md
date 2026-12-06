# 环境部署验收

启动支持 Linux 容器的 Docker。在仓库根目录或 GitHub ZIP 解压后的项目根目录执行。首次运行需要联网获取基础镜像、Debian 软件包、Rust 组件、上游基线及 crates.io 依赖。

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Environment-deployment\Verification\verify.ps1
```

使用 PowerShell 7 时，也可以执行 `pwsh -NoProfile -File ./Environment-deployment/Verification/verify.ps1`。

脚本构建并验证 Rust、RISC-V64 和 QEMU 镜像，再基于 RISC-V64 镜像构建章节测试镜像。章节镜像从上游检出 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，并打印实际检出的提交。ch2 使用 `tg-rcore-tutorial-user` 0.4.10 和 `tg-rcore-tutorial-checker` 0.4.8。

| 章节 | 自动验收 | 判定 |
| --- | --- | --- |
| ch1 | 在 `tg-rcore-tutorial-ch1` 下运行 `bash test.sh` | 脚本确认串口输出包含 `Hello, world!` |
| ch2 | 在 `tg-rcore-tutorial-ch2` 下运行 `bash test.sh` | 脚本将 `cargo run` 的输出交给 `tg-rcore-tutorial-checker --ch 2` |

两章分别运行，每章限时 300 秒。自动报告和完整日志保存在 `runs/<UTC 时间>-<运行 ID>/`，其中 `report.md` 记录项目提交、镜像 ID、工具版本、实际命令和退出码。ZIP 没有 Git 元数据时，项目提交标记为不可用。`runs/` 默认由 Git 忽略。任一步失败时，脚本保留已生成的报告和日志，并以非零状态退出。

## 首次验收记录

2026-12-06 11:04（北京时间），从项目提交 `7ae613d57b5656d7649999cd1ffb190fa6cce0f9` 运行。Docker Engine 29.8.1，容器平台 `linux/amd64`。

| 验证项 | 实际版本及结果 |
| --- | --- |
| Rust | rustc 和 Cargo 1.100.1，rustfmt 1.11.0-stable，Clippy 0.1.100。离线单元测试 1/1 通过。 |
| RISC-V64 | `riscv64gc-unknown-none-elf`，LLVM objcopy 23.1.5，GNU readelf 2.40。生成 ELF64 和裸二进制，ELF 入口地址为 `0x80200000`。 |
| QEMU | QEMU 7.2.22，OpenSBI 1.1。串口输出 `PROJ20 QEMU RV64 BOOT OK`，退出码 0。 |
| ch1 | 官方脚本确认输出 `Hello, world!`，退出码 0。 |
| ch2 | `tg-rcore-tutorial-checker` 0.4.8，五项检查全部通过，退出码 0。 |

## 组员独立复跑

2026-12-06 15:56（北京时间）开始独立复跑，运行 ID 为 `20261206T075604Z-ea70cd91b798`。项目提交为 `f6d6a82984f154f1687a1133b479676593e8380b`，章节镜像实际检出的上游提交为 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。运行平台为 Linux amd64，Docker Engine 28.4.0。实测 rustc 和 Cargo 均为 1.100.1，QEMU 7.2.22，OpenSBI 1.1，章节检查器 0.4.8。

| 验证项 | 独立复跑结果 |
| --- | --- |
| Rust、RISC-V64、QEMU | 三个镜像均构建成功并通过自检。Rust 离线单元测试 1/1 通过，RISC-V64 生成入口为 `0x80200000` 的 ELF，QEMU 输出 `PROJ20 QEMU RV64 BOOT OK`。 |
| ch1 | 运行 `bash test.sh`，确认输出 `Hello, world!`，退出码 0。 |
| ch2 | 运行 `bash test.sh`，官方检查器 5/5 通过，退出码 0。 |

复跑报告总结果为 `PASS`，ENV 验收完成。原始证据为 `ENV-recheck.tar.gz`，SHA-256 为 `6a3775027b5468500537ae16cf824af6edee5a1ec95845bdf549d0f76e91cd618`。
