#!/bin/bash

# Development setup script

echo "🚀 Setting up Web-RS development environment..."

# Check if Docker is running
if ! docker info > /dev/null 2>&1; then
    echo "❌ Docker is not running. Please start Docker and try again."
    exit 1
fi

# Start infrastructure services
echo "📦 Starting PostgreSQL and Redis..."
docker-compose up -d postgres redis

# Wait for services to be ready
echo "⏳ Waiting for services to be ready..."
sleep 10

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

# Install sqlx-cli if not present
if ! command -v sqlx &> /dev/null; then
    echo "🔧 Installing sqlx-cli..."
    cargo install sqlx-cli --no-default-features --features rustls,postgres
fi

# Run migrations
echo "🗄️  Running database migrations..."
sqlx migrate run

echo "✅ Development environment is ready!"
echo ""
echo "Next steps:"
echo "  1. Run 'cargo run' to start the development server"
echo "  2. Open http://localhost:8080/swagger-ui/ for API documentation"
echo "  3. Use 'cargo test' to run tests"
