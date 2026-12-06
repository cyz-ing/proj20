FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        binutils-riscv64-unknown-elf \
        qemu-system-misc \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/proj20-qemu
COPY smoke.S smoke.ld smoke.sh ./
RUN riscv64-unknown-elf-as -march=rv64gc -mabi=lp64d -o smoke.o smoke.S \
    && riscv64-unknown-elf-ld -T smoke.ld -o smoke.elf smoke.o \
    && rm smoke.o

CMD ["sh", "smoke.sh"]
