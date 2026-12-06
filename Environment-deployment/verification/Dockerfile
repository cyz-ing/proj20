ARG RISCV_IMAGE=proj20-verification-riscv64:local
FROM ${RISCV_IMAGE}

RUN apt-get update \
    && apt-get install -y --no-install-recommends qemu-system-misc \
    && rm -rf /var/lib/apt/lists/*
RUN rustup component add rustfmt clippy \
    && cargo install --locked --version 0.4.8 tg-rcore-tutorial-checker

WORKDIR /baseline
RUN git init \
    && git fetch --depth=1 https://github.com/rcore-os/tg-rcore-tutorial.git d6330a6db1f81c8c1cfba5ec3db9923199398f24 \
    && git checkout --detach FETCH_HEAD \
    && test "$(git rev-parse HEAD)" = d6330a6db1f81c8c1cfba5ec3db9923199398f24

# ch2 uses the crate version declared in its upstream .cargo/config.toml.
# Use the installed Rust image toolchain for both chapters and the version probe.
ENV TG_USER_DIR=/opt/tg-rcore-tutorial-user \
    RUSTUP_TOOLCHAIN=${RUST_VERSION} \
    CARGO_TERM_COLOR=never
RUN mkdir "$TG_USER_DIR" \
    && curl -fsSL https://static.crates.io/crates/tg-rcore-tutorial-user/tg-rcore-tutorial-user-0.4.10.crate -o /tmp/user.crate \
    && echo '9127118bb6b35a50b542997dcccc6abc20b03876fedb1d9867b5a33756818474  /tmp/user.crate' | sha256sum -c - \
    && tar -xzf /tmp/user.crate -C "$TG_USER_DIR" --strip-components=1 \
    && printf '\n[workspace]\n' >> "$TG_USER_DIR/Cargo.toml" \
    && rm /tmp/user.crate
