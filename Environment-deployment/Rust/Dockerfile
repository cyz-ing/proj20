FROM rust:bookworm

RUN rustup component add rustfmt clippy

WORKDIR /opt/proj20-rust-smoke
COPY smoke/ ./

CMD ["cargo", "test", "--locked", "--offline"]
