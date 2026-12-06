FROM rust:bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends binutils-riscv64-unknown-elf \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add riscv64gc-unknown-none-elf \
    && rustup component add rust-src llvm-tools-preview \
    && cargo install --locked --version 0.4.0 cargo-binutils

COPY link.ld smoke.rs smoke.sh /opt/proj20-riscv64/
WORKDIR /work
CMD ["bash", "/opt/proj20-riscv64/smoke.sh"]
