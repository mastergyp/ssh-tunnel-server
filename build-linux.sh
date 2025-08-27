#!/bin/bash
set -e

echo "Building Linux binaries using Docker..."

# Build the Docker image
docker build -t tunnel-builder .

# Create container and extract binaries
docker create --name tunnel-extract tunnel-builder

# Extract binaries to local directory
mkdir -p ./linux-binaries
docker cp tunnel-extract:/usr/local/bin/tunnel-server ./linux-binaries/
docker cp tunnel-extract:/usr/local/bin/tunnel-client ./linux-binaries/

# Clean up container
docker rm tunnel-extract

echo "Linux binaries created in ./linux-binaries/"
ls -la ./linux-binaries/

# Test binaries
echo "Testing server binary:"
docker run --rm tunnel-builder /usr/local/bin/tunnel-server --help

echo "Testing client binary:"
docker run --rm tunnel-builder /usr/local/bin/tunnel-client --help

echo "Build completed successfully!"