@echo off
echo Starting PostgreSQL and Redis...
docker-compose up -d postgres redis

echo.
echo Waiting for services to be ready...
timeout /t 3 /nobreak > nul

echo.
echo Building and running web server...
cargo run --bin web-server

pause