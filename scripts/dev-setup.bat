@echo off
REM Development setup script for Windows

echo 🚀 Setting up Web-RS development environment...

REM Check if Docker is running
docker info >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ Docker is not running. Please start Docker and try again.
    exit /b 1
)

REM Start infrastructure services
echo 📦 Starting PostgreSQL and Redis...
docker-compose up -d postgres redis

REM Wait for services to be ready
echo ⏳ Waiting for services to be ready...
timeout /t 10 /nobreak >nul

REM Check if cargo is installed
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ Rust/Cargo is not installed. Please install Rust from https://rustup.rs/
    exit /b 1
)

REM Install sqlx-cli if not present
where sqlx >nul 2>&1
if %errorlevel% neq 0 (
    echo 🔧 Installing sqlx-cli...
    cargo install sqlx-cli --no-default-features --features rustls,postgres
)

REM Run migrations
echo 🗄️  Running database migrations...
sqlx migrate run

echo ✅ Development environment is ready!
echo.
echo Next steps:
echo   1. Run 'cargo run' to start the development server
echo   2. Open http://localhost:8080/swagger-ui/ for API documentation
echo   3. Use 'cargo test' to run tests
