# syntax=docker/dockerfile:1
FROM rust:1.85-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

COPY migrations ./migrations
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/fleet-api /usr/local/bin/fleet-api
RUN mkdir -p /var/lib/fleet/uploads

EXPOSE 8080
CMD ["fleet-api"]
