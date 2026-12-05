# Rust 开发环境

基于 Debian Bookworm 的官方 Rust 镜像，提供稳定版 Rust、Cargo、rustfmt 和 Clippy。容器内的 Rust 面向构建主机的平台，可用来编译和测试普通 Rust crate。

## 构建与验证

启动支持 Linux 容器的 Docker 引擎。从仓库根目录（下载 ZIP 时，从解压出的项目根目录）执行以下命令。首次构建需要网络访问。

```sh
docker build -t proj20-rust environment-deployment/Rust
docker run --rm --network none proj20-rust
```

默认命令会编译自检 crate，并运行其中的单元测试。看到 `1 passed` 且容器退出码为 `0` 即表示验证通过。自检 crate 没有第三方依赖，可在禁用容器网络时运行。

需要查看工具链版本时，可执行以下命令。

```sh
docker run --rm proj20-rust rustc --version
docker run --rm proj20-rust cargo --version
docker run --rm proj20-rust cargo fmt --version
docker run --rm proj20-rust cargo clippy --version
```

## 测试自己的 crate

在包含 `Cargo.toml` 的目录执行下列命令。该目录会挂载到 `/work`，编译产物写入容器内的 `/tmp/cargo-target`。

```sh
docker run --rm -v "${PWD}:/work" -w /work -e CARGO_TARGET_DIR=/tmp/cargo-target proj20-rust cargo test
```
