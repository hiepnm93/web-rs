# Hướng dẫn Build và Chạy với Docker

## Build và Chạy Nhanh

### Windows
```bash
# Build Docker image
scripts\docker-build.bat

# Khởi động services
scripts\docker-start.bat

# Dừng services
scripts\docker-stop.bat
```

### Linux/Mac
```bash
# Build Docker image
./scripts/docker-build.sh

# Khởi động services
./scripts/docker-start.sh

# Dừng services
./scripts/docker-stop.sh
```

## Sử dụng Docker Compose Trực tiếp

### Build image
```bash
docker-compose build
```

### Khởi động tất cả services
```bash
docker-compose up -d
```

### Xem logs
```bash
# Xem logs của tất cả services
docker-compose logs -f

# Xem logs của service cụ thể
docker-compose logs -f backend
docker-compose logs -f postgres
docker-compose logs -f redis
```

### Dừng services
```bash
docker-compose down
```

### Dừng và xóa volumes (xóa dữ liệu)
```bash
docker-compose down -v
```

## Kiểm tra Services

Sau khi khởi động, các services sẽ chạy tại:

- **Web Server**: http://localhost:3000
- **PostgreSQL**: localhost:5432
  - Database: web_rs_db
  - User: postgres
  - Password: password
- **Redis**: localhost:6379

## Test API

### Health Check
```bash
curl http://localhost:3000/api/health
```

### Đăng ký người dùng mới
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "username": "testuser",
    "password": "password123",
    "full_name": "Test User"
  }'
```

### Đăng nhập
```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "password": "password123"
  }'
```

## Troubleshooting

### Lỗi SSL Certificate khi build
Nếu gặp lỗi SSL certificate, sử dụng `Dockerfile.simple` thay vì `Dockerfile` chính.

### Port đã được sử dụng
Nếu các port 3000, 5432, hoặc 6379 đã được sử dụng, bạn có thể:
1. Dừng services đang chạy trên các port đó
2. Hoặc thay đổi port mapping trong `docker-compose.yml`

### Database connection refused
Đảm bảo PostgreSQL container đã khởi động hoàn toàn trước khi backend kết nối:
```bash
# Kiểm tra status của containers
docker-compose ps

# Restart backend nếu cần
docker-compose restart backend
```

## Development với Docker

### Rebuild sau khi thay đổi code
```bash
docker-compose build --no-cache backend
docker-compose up -d backend
```

### Chạy migrations thủ công
```bash
docker-compose exec backend /app/web-server migrate
```

### Truy cập shell của container
```bash
# Backend
docker-compose exec backend /bin/bash

# PostgreSQL
docker-compose exec postgres psql -U postgres -d web_rs_db

# Redis
docker-compose exec redis redis-cli
```

## Production Deployment

Cho production, nên:
1. Sử dụng secrets management cho passwords
2. Enable TLS/HTTPS
3. Sử dụng Docker Swarm hoặc Kubernetes
4. Setup monitoring và logging
5. Configure health checks và auto-restart