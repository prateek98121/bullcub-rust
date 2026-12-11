FROM rust:1.86-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl && rm -rf /var/lib/apt/lists/*
RUN rustup target add wasm32-unknown-unknown
RUN curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xz -C /usr/local/bin
COPY . .
RUN cd crates/bullcub-web && trunk build --release
RUN cargo build --release -p bullcub-server

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/bullcub-server /usr/local/bin/bullcub-server
COPY --from=builder /app/dist ./dist
COPY --from=builder /app/static ./static
ENV PORT=3000
# All player and class data lives in /app/.data/bullcub.json. Mount a volume
# here or it is lost on every redeploy:  docker run -v bullcub-data:/app/.data ...
VOLUME /app/.data
EXPOSE 3000
CMD ["bullcub-server"]
