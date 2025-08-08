# Chạy Local Development

## Cách 1: Chạy trực tiếp

### 1. Khởi động PostgreSQL và Redis
```bash
docker-compose up -d postgres redis
```

### 2. Tạo file .env
```bash
cp .env.example .env
```

Nội dung .env:
```
PORT=3000
DATABASE_URL=postgresql://postgres:password@localhost:5432/web_rs_db
REDIS_URL=redis://localhost:6379
JWT_SECRET=your-secret-key-change-in-production
CORS_ORIGIN=http://localhost:3000
RUST_LOG=debug
```

### 3. Chạy migrations (nếu có sqlx-cli)
```bash
cd cmd/web-server
sqlx migrate run
```

### 4. Chạy server
```bash
cargo run --bin web-server
```

## Cách 2: Build và chạy release
```bash
cargo build --release --bin web-server
./target/release/web-server
```

## Test API

### Health check
```bash
curl http://localhost:3000/api/health
```

### Đăng ký user
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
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
    "email": "test@example.com",
    "password": "password123"
  }'
```

## Troubleshooting

### Lỗi database connection
- Đảm bảo PostgreSQL đang chạy: `docker-compose ps postgres`
- Kiểm tra DATABASE_URL trong .env

### Lỗi port đã được sử dụng
- Thay đổi PORT trong .env
- Hoặc dừng process đang dùng port 3000