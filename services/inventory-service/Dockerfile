# syntax=docker/dockerfile:1.4
# Multi-stage Dockerfile for Inventory Service

# Stage 1: Build
FROM rust:1.88-slim AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy shared library first (requires root context)
COPY shared/rust-common /shared/rust-common

# Copy Cargo files
COPY services/inventory-service/Cargo.toml ./

# Create dummy main.rs to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo update -p home --precise 0.5.9 || true

# Build dependencies with BuildKit cache mount
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --release && \
    rm -rf src && \
    rm -f target/release/inventory-service target/release/deps/inventory_service*

# Copy source code
COPY services/inventory-service/src ./src

# Build the application with BuildKit cache mount
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    touch src/main.rs && cargo build --release && \
    cp target/release/inventory-service /app/inventory-service-bin

# Stage 2: Runtime
FROM debian:bookworm-slim

# Install runtime dependencies and stress-ng for chaos engineering
RUN apt-get update && apt-get install -y \
    libpq5 \
    ca-certificates \
    wget \
    stress-ng \
    iproute2 \
    procps \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Create non-root user
RUN groupadd -g 1001 appuser && \
    useradd -r -u 1001 -g appuser appuser

# Copy binary from builder stage
COPY --from=builder /app/inventory-service-bin ./inventory-service

# Change ownership
RUN chown -R appuser:appuser /app

# Switch to non-root user
USER appuser

# Expose port
EXPOSE 8051

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=40s --retries=3 \
    CMD wget --no-verbose --tries=1 --spider http://127.0.0.1:8051/health || exit 1

# Run the application
CMD ["./inventory-service"]

