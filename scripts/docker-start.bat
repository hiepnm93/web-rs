@echo off
echo Starting services with Docker Compose...
docker-compose up -d

echo Waiting for services to be ready...
timeout /t 5 /nobreak > nul

echo.
echo Services started!
echo - PostgreSQL: localhost:5432
echo - Redis: localhost:6379
echo - Web server: http://localhost:3000
echo.
echo View logs: docker-compose logs -f
echo Stop services: docker-compose down