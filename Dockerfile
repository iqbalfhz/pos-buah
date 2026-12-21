FROM node:26-trixie-slim AS frontend
WORKDIR /app
COPY .npmrc package.json package-lock.json ./
RUN npm ci
COPY tsconfig.json vite.config.ts ./
COPY public ./public
COPY resources ./resources
RUN npm run build

FROM rust:1-trixie AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY database ./database
COPY src ./src
# The caches stay on the build server, so the next build only compiles what changed.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/pos-buah /pos-buah

FROM mysql:9.7 AS mysql

FROM debian:trixie-slim
# curl is for the health check, and libncurses6 is for the mysql program.
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates curl libncurses6 \
    && rm -rf /var/lib/apt/lists/*
# Debian's own packages are MariaDB's, which refuse the options backup:run needs.
COPY --from=mysql /usr/bin/mysql /usr/bin/mysqldump /usr/local/bin/

WORKDIR /app
COPY --from=backend /pos-buah ./
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
RUN useradd --system app && install --directory --owner=app storage
USER app

# There is no .env here. Without these, sessions live in the cookie and login limits reset on every deploy.
ENV DB_CONNECTION=mysql SESSION_DRIVER=database CACHE_STORE=database
ENV APP_ENV=production SERVER_HOST=0.0.0.0
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=60s CMD ["curl", "--fail", "--silent", "http://127.0.0.1:8000/up"]

# When a migration fails the container stops, so Coolify keeps the previous version online.
CMD ["sh", "-c", "./pos-buah migrate --force && exec ./pos-buah"]
