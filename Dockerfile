# Multi-stage build for cross compilation
FROM --platform=linux/amd64 rust:1.75 AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy source code
COPY . .

# Build the binaries
RUN cargo build --release

# Runtime stage
FROM --platform=linux/amd64 ubuntu:22.04

RUN apt-get update && apt-get install -y \
    ca-certificates \
    ssh \
    && rm -rf /var/lib/apt/lists/*

# Copy binaries
COPY --from=builder /app/target/release/tunnel-server /usr/local/bin/tunnel-server
COPY --from=builder /app/target/release/tunnel-client /usr/local/bin/tunnel-client

# Make binaries executable
RUN chmod +x /usr/local/bin/tunnel-server /usr/local/bin/tunnel-client

# Create directories for keys and config
RUN mkdir -p /var/lib/tunnel-server/keys /var/lib/tunnel-client/ssh /etc/tunnel

WORKDIR /etc/tunnel

CMD ["/bin/bash"]