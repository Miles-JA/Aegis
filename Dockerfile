
FROM rust:latest AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

FROM debian:trixie-slim

WORKDIR /app

# Install CA certificates for Reqwest
RUN apt-get update && apt-get install -y ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/aegis /app/aegis
COPY --from=builder /app/migrations app/migrations

EXPOSE 8001

CMD ["/app/aegis"]
