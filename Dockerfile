# Build stage
FROM rust:1.88.0-slim-bookworm as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy workspace files
COPY Cargo.toml ./
COPY Cargo.lock ./
COPY cmd ./cmd
COPY services ./services

# Build the application
RUN cargo build --release --bin web-server

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/web-server /app/web-server

# Copy migrations
COPY cmd/web-server/migrations /app/migrations

EXPOSE 3000

CMD ["./web-server"]