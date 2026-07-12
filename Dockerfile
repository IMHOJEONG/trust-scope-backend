FROM rust:1.96-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/trust-scope-scanner /usr/local/bin/trust-scope-scanner

ENV APP_HOST=0.0.0.0
ENV PORT=8080
EXPOSE 8080

CMD ["trust-scope-scanner"]
