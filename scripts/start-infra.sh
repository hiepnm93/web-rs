#!/bin/bash

echo "🚀 Starting Web-RS infrastructure..."

# Start only PostgreSQL and Redis
docker-compose up -d postgres redis

echo "✅ Infrastructure started!"
echo ""
echo "Services running:"
echo "  - PostgreSQL: localhost:5432"
echo "  - Redis: localhost:6379"
echo ""
echo "To start the application, run: cargo run"
