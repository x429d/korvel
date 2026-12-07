FROM node:24-slim AS frontend

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY resources ./resources
COPY public ./public
COPY tsconfig.json vite.config.ts ./

RUN npm run build:ssr

FROM rust:1-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY .cargo ./.cargo

RUN cargo build --release

FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 curl nodejs \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kolema /usr/local/bin/kolema
COPY --from=frontend /app/public ./public
COPY --from=frontend /app/bootstrap/ssr ./bootstrap/ssr
COPY resources/views ./resources/views
COPY storage ./storage

RUN mkdir -p storage/app storage/logs

EXPOSE 8000

CMD ["kolema"]
