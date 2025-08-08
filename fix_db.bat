@echo off
echo Creating and setting up web_rs database...

REM Check if PostgreSQL is running
pg_isready -h localhost -p 5432
if %errorlevel% neq 0 (
    echo ERROR: PostgreSQL is not running on localhost:5432
    echo Please start PostgreSQL and try again
    pause
    exit /b 1
)

echo Setting up database schema...
psql -U postgres -h localhost -f setup_db.sql

if %errorlevel% equ 0 (
    echo SUCCESS: Database setup complete
    echo Now running tests to verify schema...
    cd /d %~dp0
    cargo test simple_db_test --package web-server -- --nocapture
) else (
    echo ERROR: Database setup failed
    echo Make sure PostgreSQL is running and you have the correct credentials
)

pause