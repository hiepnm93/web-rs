@echo off
echo Starting development infrastructure (PostgreSQL + Redis)...
docker-compose -f docker-compose.dev.yml up -d

echo.
echo Waiting for services to be ready...
timeout /t 5 /nobreak > nul

echo.
echo Infrastructure ready!
echo - PostgreSQL: localhost:5432
echo - Redis: localhost:6379
echo.
echo Now run your backend locally:
echo   cargo run --bin web-server
echo.
echo Or with auto-reload:
echo   cargo watch -x "run --bin web-server"