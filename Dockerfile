FROM rust:1-slim-bookworm AS build

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY wasm ./wasm
RUN cargo build --release --bin card-img-gen

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=build /app/target/release/card-img-gen /app/card-img-gen
COPY public ./public

ENV PORT=3000 \
    ASSETS_DIR=/app/public \
    DATA_CODE_ANALYZER_RESULT_ENDPOINT=https://play.piovium.org/api/data_code_analyzer_result \
    ASSETS_MANAGER_OPTIONS={}

EXPOSE 3000
CMD ["/app/card-img-gen", "serve"]
