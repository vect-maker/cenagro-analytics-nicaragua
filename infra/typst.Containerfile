FROM ghcr.io/typst/typst:latest AS typst-bin

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    fonts-liberation \
    && rm -rf /var/lib/apt/lists/*

COPY --from=typst-bin /bin/typst /usr/local/bin/typst

WORKDIR /app

ENV XDG_CACHE_HOME=/tmp/.cache
ENV TYPST_FONT_PATHS=/app/paper/fonts

ENTRYPOINT ["typst"]
