FROM rust:1.96.0-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends libpcap-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --locked --release

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends libpcap0.8t64 curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /build/target/release/forenzika /usr/local/bin/forenzika
COPY --from=build --chown=65534:65534 /build/src/assets/fonts ./src/assets/fonts
USER nobody
EXPOSE 4000
CMD ["forenzika"]
