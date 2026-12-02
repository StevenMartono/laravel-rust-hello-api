# Build stage — rust:1.100-slim-bookworm because Cargo.toml pins rust-version = "1.99"
# (rust:1.85-slim fails at resolve time). Keep the runtime on the same Debian release
# (bookworm) so the linked binary's glibc matches; a trixie runtime would fail with
# GLIBC_2.xx not found.
FROM rust:1.100-slim-bookworm AS builder
WORKDIR /app

# The repo's .cargo/config.toml redirects build output elsewhere; pin the artifact dir
# explicitly so the runtime COPY below always resolves.
ENV CARGO_TARGET_DIR=/app/target

# Cache the dependency layer against a stub crate: Cargo.toml declares both a bin
# (src/main.rs, package hello-api) and a lib ([lib] name = "app", src/lib.rs), so stub both.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src \
    && printf 'fn main() {}\n' > src/main.rs \
    && : > src/lib.rs \
    && cargo build --release \
    && rm -rf src

COPY . .
RUN cargo build --release

# Runtime stage — same Debian/glibc family as the builder.
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/hello-api /app/hello-api
COPY entrypoint.sh /app/entrypoint.sh
RUN chmod +x /app/hello-api /app/entrypoint.sh \
    && mkdir -p /app/storage/app /app/storage/logs

# The framework defaults to 127.0.0.1:8000, which is unreachable from outside a
# container: bind all interfaces on the port the platform exposes.
# APP_URL is deliberately NOT baked in: TrustHosts 400s any request whose Host
# doesn't match it outside `local`/`testing`, so the deployment must set
# APP_URL to its public host (e.g. https://rust.103.77.78.125.nip.io).
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=3000 \
    APP_ENV=production \
    APP_DEBUG=false

EXPOSE 3000
ENTRYPOINT ["/app/entrypoint.sh"]
