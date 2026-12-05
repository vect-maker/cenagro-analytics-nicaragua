# syntax=docker/dockerfile:1

ARG COMPILER_IMAGE=localhost/compiler-integrador-3:dev
FROM ${COMPILER_IMAGE} AS base
WORKDIR /app
ENV CARGO_TERM_COLOR=always \
    CARGO_TARGET_DIR=/opt/cargo-target

# --- Debug builder (fast debug binary with cached registry & target) ---
FROM base AS debug-builder
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,target=/opt/cargo-target,sharing=locked \
    cargo build && \
    cp /opt/cargo-target/debug/cenagro-cli /usr/local/bin/cenagro-cli && \
    strip --strip-debug /usr/local/bin/cenagro-cli

# --- Production builder (release binary with cached registry & target) ---
FROM base AS prod-builder
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,target=/opt/cargo-target,sharing=locked \
    cargo build --release && \
    cp /opt/cargo-target/release/cenagro-cli /usr/local/bin/cenagro-cli

# --- Debug runtime (default: Debian Trixie slim) ---
FROM docker.io/library/debian:trixie-slim AS transformer-debug
RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*
RUN useradd -ms /bin/bash appuser
USER appuser
COPY --from=debug-builder /usr/local/bin/cenagro-cli /usr/local/bin/cenagro-cli
WORKDIR /app
ENTRYPOINT ["/usr/local/bin/cenagro-cli"]

# --- Production runtime (distroless Debian 13 / Trixie, non-root) ---
FROM gcr.io/distroless/cc-debian13:nonroot AS transformer-prod
COPY --from=prod-builder /usr/local/bin/cenagro-cli /usr/local/bin/cenagro-cli
WORKDIR /app
ENTRYPOINT ["/usr/local/bin/cenagro-cli"]
