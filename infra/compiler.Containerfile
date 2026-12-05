FROM docker.io/library/rust:1.100.1-slim-trixie

RUN apt-get update && apt-get install -y --no-install-recommends \
    mold \
    clang \
    build-essential \
    cmake \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV CARGO_TERM_COLOR=always
ENV CARGO_TARGET_DIR=/opt/cargo-target
ENV CC=clang
ENV CXX=clang++
ENV RUSTFLAGS="-C link-arg=-fuse-ld=mold -C target-cpu=native"
