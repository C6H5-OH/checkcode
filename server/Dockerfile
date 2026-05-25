FROM rust:1.82-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/checkcode-relay /usr/local/bin/
EXPOSE 8080
ENV RELAY_ADDR=0.0.0.0:8080
CMD ["checkcode-relay"]
