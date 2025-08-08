@echo off
echo ================================
echo  Web-RS Development Environment
echo ================================
echo.

echo 1. Starting PostgreSQL and Redis...
docker-compose -f docker-compose.dev.yml up -d

echo.
echo 2. Waiting for services...
timeout /t 3 /nobreak > nul

echo.
echo 3. Services Ready:
echo    PostgreSQL: localhost:5432
echo    Redis:      localhost:6379
echo.

echo 4. Now run the backend:
echo.
echo    cargo run --bin web-server
echo.
echo    Or with auto-reload:
echo    cargo watch -x "run --bin web-server"
echo.

echo 5. Test API:
echo    curl http://localhost:3000/api/health
echo.

echo ================================
echo  Happy coding! 🦀
echo ================================

pause