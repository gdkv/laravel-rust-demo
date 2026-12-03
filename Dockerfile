FROM node:24-bookworm AS node

FROM rust:latest

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git libssl-dev pkg-config xz-utils \
    && rm -rf /var/lib/apt/lists/*

COPY --from=node /usr/local/ /usr/local/

RUN curl -fsSL https://laravel.com/install.sh -o /tmp/laravel-install.sh \
    && LARAVEL_CLI_INSTALL_DIR=/usr/local/bin sh /tmp/laravel-install.sh \
    && rm /tmp/laravel-install.sh

WORKDIR /workspace
