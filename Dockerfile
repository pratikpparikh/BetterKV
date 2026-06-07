# BetterKV server image.
# Reproduces the original runtime (debian base, /data volume, betterkv user,
# ENTRYPOINT betterkv-server). The Linux build requires the tokio_unstable cfg
# (tokio io-uring feature); .cargo/config.toml only sets it for the gnu target,
# so we pass it via RUSTFLAGS to cover the build container's native arch too.
FROM rust:1-bookworm AS build
WORKDIR /app
COPY . .
ENV RUSTFLAGS="--cfg tokio_unstable"
RUN cargo build --release -p betterkv-server

FROM debian:bookworm-slim
RUN useradd -r -m -d /data -s /usr/sbin/nologin betterkv
COPY --from=build /app/target/release/betterkv-server /usr/local/bin/betterkv-server
WORKDIR /data
USER betterkv
EXPOSE 6379
VOLUME ["/data"]
# Tool-free liveness: check that port 6379 (0x18EB) is bound in /proc/net/tcp.
# No nc/redis-cli needed. Compose may override this.
HEALTHCHECK --interval=10s --timeout=5s --start-period=10s --retries=5 \
  CMD grep -qi ':18EB' /proc/net/tcp 2>/dev/null || grep -qi ':18EB' /proc/net/tcp6 2>/dev/null || exit 1
ENTRYPOINT ["betterkv-server"]
# Default flags; the homelab compose overrides this with the config file path
# (/etc/betterkv/betterkv.conf).
CMD ["--bind", "0.0.0.0", "--port", "6379", "--dir", "/data"]
