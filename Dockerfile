FROM rust:1.100.1-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake git ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock config.example.toml ./
COPY src src
RUN cargo build --locked --release

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/helper /usr/local/bin/helper
USER 10001:10001
ENTRYPOINT ["helper"]
CMD ["run"]
