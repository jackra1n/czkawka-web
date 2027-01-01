# Stage 1: Frontend Build
FROM oven/bun:1 AS frontend-builder

WORKDIR /app/frontend
COPY frontend/package.json frontend/bun.lock ./
RUN bun install --frozen-lockfile

COPY frontend/ ./
RUN bun run build

# Stage 2: Backend Build
FROM rust:1-alpine AS backend-builder

RUN apk add --no-cache make

WORKDIR /app/backend

# Copy dependency configs first to cache dependency compilation
COPY backend/Cargo.toml backend/Cargo.lock ./

# Create dummy source files to compile dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release --locked

# Clean up dummy build files of our package (but keep dependencies in target/release/deps)
RUN rm -rf src/ target/release/deps/backend* target/release/backend*

# Now copy the real source code
COPY backend/src ./src

# Build the actual backend application (touch so cargo doesn't treat the copied sources as older than the dummy build)
RUN touch src/main.rs && cargo build --release --locked

# Stage 3: Runtime
FROM alpine:3.25 AS runtime

RUN apk add --no-cache ffmpeg su-exec && \
    mkdir /data && chown 1000:1000 /data

WORKDIR /app

COPY --chmod=755 scripts/entrypoint.sh /entrypoint.sh
COPY --from=backend-builder /app/backend/target/release/backend /app/backend/backend
COPY --from=frontend-builder /app/frontend/build /app/frontend/build

ENV HOME=/data
ENV DEFAULT_SCAN_PATH=/mnt/files
ENV RUST_LOG=warn,backend=info
ENV PORT=6198
VOLUME ["/data"]
EXPOSE 6198

HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD wget -q -Y off --spider http://127.0.0.1:${PORT}/api/health || exit 1

ENTRYPOINT ["/entrypoint.sh"]
CMD ["/app/backend/backend"]
