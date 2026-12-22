FROM rust:1.85-slim AS builder
WORKDIR /app
COPY Cargo.toml rust-toolchain.toml ./
COPY services/api/Cargo.toml services/api/Cargo.toml
COPY services/api/src services/api/src
COPY services/api/migrations services/api/migrations
RUN cargo build --release -p miam-africa-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/miam-africa-api /usr/local/bin/miam-africa-api
ENV API_HOST=0.0.0.0 API_PORT=8080
EXPOSE 8080
CMD ["miam-africa-api"]
