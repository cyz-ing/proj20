# RISC-V 64 裸机构建环境

Docker 镜像以 Debian Bookworm 为基础，包含 Rust 的 `riscv64gc-unknown-none-elf` 目标、`rust-src`、LLVM 工具、Cargo Binutils 以及 Debian 的 RISC-V 裸机 GNU Binutils。该目标用于编译 `#![no_std]` 程序。

## 构建并验证

启动 Docker Desktop 或 Linux 上的 Docker Engine，使用 Linux 容器。从仓库根目录或解压后的 ZIP 根目录执行以下命令。首次构建需要访问镜像仓库、Debian 软件源、Rust 分发站和 crates.io。

```sh
docker build -t proj20-riscv64 environment-deployment/RISC-V64
docker run --rm proj20-riscv64
```

自检会把一个无外部依赖的 Rust 程序编译并链接为 ELF，检查其 ELF64 格式、RISC-V 指令集架构和 `0x80200000` 入口地址，再用 `rust-objcopy` 导出裸二进制。自检通过后显示“RISC-V 64 裸机交叉编译通过”。

## 构建自己的 Cargo 工程

在包含 `Cargo.toml` 和目标所需链接配置的源码目录中执行。Cargo 从容器中的 `/work` 读取源码，默认将产物写入宿主机当前目录的 `target/`。

```sh
docker run --rm --mount "type=bind,source=$(pwd),target=/work" proj20-riscv64 cargo build --target riscv64gc-unknown-none-elf
```

PowerShell 也支持上面的 `$(pwd)` 写法。若 Git Bash 自动转换 Docker 命令中的 Linux 路径，请在调用 Docker 前设置 `MSYS_NO_PATHCONV=1`，或改用 PowerShell。

## 用 QEMU 启动自检产物

构建 `proj20-qemu` 镜像后，在项目根目录用 PowerShell 保存并启动自检 ELF。看到 `RISC-V64 smoke OK` 后，程序会通过 OpenSBI 关机。

```powershell
New-Item -ItemType Directory -Force .\riscv64-smoke | Out-Null
$output = (Resolve-Path .\riscv64-smoke).Path
docker run --rm --network none --mount "type=bind,source=$output,target=/out" proj20-riscv64 bash /opt/proj20-riscv64/smoke.sh /out
docker run --rm --network none --mount "type=bind,source=$output,target=/out,readonly" proj20-qemu timeout 20s qemu-system-riscv64 -machine virt -m 128M -smp 1 -bios default -nographic -kernel /out/smoke.elf
```

[Rust 裸机目标说明](https://doc.rust-lang.org/nightly/rustc/platform-support/riscv64-unknown-none-elf.html) · [Debian 裸机 Binutils 包](https://packages.debian.org/bookworm/binutils-riscv64-unknown-elf)
