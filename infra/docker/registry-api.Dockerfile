# registry-api (rdd). Sin verificar contra el framework real: ajústelo tras el primer `cargo build`.
# Contexto de construcción: la raíz del monorepo.
FROM rust:1-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock* rust-toolchain.toml ./
COPY apps/registry-api apps/registry-api
COPY crates crates
RUN cargo build --release -p registry-api

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/registry-api /usr/local/bin/registry-api
COPY apps/registry-api/migrations /migrations
ENV RUST_LOG=info
EXPOSE 3000
USER nobody
CMD ["registry-api"]
