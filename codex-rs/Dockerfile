# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS builder
WORKDIR /app

# Leverage Docker layer caching for dependencies
COPY Cargo.toml ./
RUN mkdir -p src && printf 'fn main(){}\n' > src/main.rs
RUN cargo build --release || true
RUN rm -rf src

# Build the actual application
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/codex-discord-agent /usr/local/bin/codex-discord-agent

ENV RUST_LOG=info

ENTRYPOINT ["codex-discord-agent"]
