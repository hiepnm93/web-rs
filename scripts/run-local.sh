#!/bin/bash

echo "Starting PostgreSQL and Redis..."
docker-compose up -d postgres redis

echo
echo "Waiting for services to be ready..."
sleep 3

echo
echo "Building and running web server..."
cargo run --bin web-server