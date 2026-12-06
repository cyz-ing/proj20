# QEMU RISC-V 64 环境

镜像基于 Debian Bookworm。`qemu-system-misc` 提供 `qemu-system-riscv64` 和默认的 OpenSBI 固件依赖。容器使用 `virt` 虚拟板，支持通过串口运行 RISC-V 64 裸机程序。

## 构建与验证

启动支持 Linux 容器的 Docker。从仓库根目录执行以下命令，通过 GitHub ZIP 下载后也可在解压目录的根目录执行。

```text
docker build -t proj20-qemu Environment-deployment/QEMU
docker run --rm proj20-qemu
```

验证会输出 QEMU 版本和 OpenSBI 启动日志。最小裸机程序在串口打印 `PROJ20 QEMU RV64 BOOT OK` 后，通过 SBI 调用关机。验证要求看到该标记且 QEMU 正常退出。如果 20 秒内未退出，容器会报告超时并返回非零状态。

## 运行自己的内核

在 PowerShell 中，从仓库根目录执行以下命令。将 `kernel.elf` 换成仓库内已构建的 RV64 S-mode 内核相对路径。

```powershell
docker run --rm -it --mount "type=bind,source=$($PWD.Path),target=/work,readonly" proj20-qemu qemu-system-riscv64 -machine virt -m 128M -smp 1 -bios default -nographic -kernel /work/kernel.elf
```

内核可通过 SBI 关机。也可按 `Ctrl+A`，松开后按 `X` 退出 QEMU。

QEMU 的板级模型和固件选项见 [QEMU RISC-V 系统模拟文档](https://www.qemu.org/docs/master/system/target-riscv.html) 和 [QEMU virt 虚拟板文档](https://www.qemu.org/docs/master/system/riscv/virt.html)。
