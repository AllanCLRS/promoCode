FROM rust:1.100-bookworm

# Formatter and linter, run with the same commands as the CI.
RUN rustup component add rustfmt clippy

# The container runs as the host user (see docker-compose.yml), who has no home in the image.
# Cargo's registry and the build output live on named volumes, which copy these world-writable
# directories when first created, so any uid can use them and builds survive restarts.
ENV HOME=/tmp \
    CARGO_HOME=/cargo \
    CARGO_TARGET_DIR=/target \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
RUN mkdir -p /cargo /target && chmod 1777 /cargo /target

WORKDIR /var/www/backendRust

COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

EXPOSE 8000

ENTRYPOINT ["entrypoint.sh"]
# Compiles on first start (a few minutes), then serves the API.
CMD ["cargo", "run"]
