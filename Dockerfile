FROM rust:1.75 as builder

WORKDIR /app

# Install cargo-chef for faster builds
RUN cargo install cargo-chef

# Prepare dependencies
COPY Cargo.toml Cargo.lock ./
RUN cargo chef prepare --recipe-path recipe.json

# Build dependencies
RUN cargo chef cook --release --recipe-path recipe.json

# Copy source code
COPY . .

# Build the application
RUN cargo build --release

# Runtime image
FROM debian:bookworm-slim

# Install ca-certificates for HTTPS requests
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -m -u 1000 appuser

# Copy binary from builder
COPY --from=builder /app/target/release/server /usr/local/bin/server

# Switch to non-root user
USER appuser

# Expose port
EXPOSE 3000

# Run the application
CMD ["server"]