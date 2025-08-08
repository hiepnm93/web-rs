@echo off
echo Creating and setting up web_rs database...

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
    echo You can also run the SQL manually:
    echo   psql -U postgres -h localhost -f setup_db.sql
)

pause