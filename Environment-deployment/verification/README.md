# 环境部署验收

启动支持 Linux 容器的 Docker。在仓库根目录或 GitHub ZIP 解压后的项目根目录执行。首次运行需要联网获取基础镜像、Debian 软件包、Rust 组件、上游基线及 crates.io 依赖。

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Environment-deployment\verification\verify.ps1
```

使用 PowerShell 7 时，也可以执行 `pwsh -NoProfile -File ./Environment-deployment/verification/verify.ps1`。

脚本构建并验证 Rust、RISC-V64 和 QEMU 镜像，再基于 RISC-V64 镜像构建章节测试镜像。章节镜像从上游检出 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`，并打印实际检出的提交。ch2 使用 `tg-rcore-tutorial-user` 0.4.10 和 `tg-rcore-tutorial-checker` 0.4.8。

| 章节 | 自动验收 | 判定 |
| --- | --- | --- |
| ch1 | 在 `tg-rcore-tutorial-ch1` 下运行 `bash test.sh` | 脚本确认串口输出包含 `Hello, world!` |
| ch2 | 在 `tg-rcore-tutorial-ch2` 下运行 `bash test.sh` | 脚本将 `cargo run` 的输出交给 `tg-rcore-tutorial-checker --ch 2` |

两章分别运行，每章限时 300 秒。自动报告和完整日志保存在 `runs/<UTC 时间>-<运行 ID>/`，其中 `report.md` 记录项目提交、镜像 ID、工具版本、实际命令和退出码。ZIP 没有 Git 元数据时，项目提交标记为不可用。`runs/` 默认由 Git 忽略。任一步失败时，脚本保留已生成的报告和日志，并以非零状态退出。
