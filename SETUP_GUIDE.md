# Hướng dẫn Chạy Project

## Prerequisites

### 1. Cài đặt Rust
```bash
# Windows
# Download từ https://rustup.rs/ và chạy rustup-init.exe

# Linux/Mac
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 2. Cài đặt Docker
- Windows: Docker Desktop
- Linux: Docker CE + Docker Compose
- Mac: Docker Desktop

### 3. Cài đặt SQLx CLI (optional)
```bash
cargo install sqlx-cli --no-default-features --features postgres
```

## Chạy Project

### Cách 1: Sử dụng Script (Khuyến nghị)

**Windows:**
```bash
scripts\run-local.bat
```

**Linux/Mac:**
```bash
chmod +x scripts/run-local.sh
./scripts/run-local.sh
```

### Cách 2: Chạy thủ công

1. **Khởi động Database:**
```bash
docker-compose up -d postgres redis
```

2. **Chạy server:**
```bash
cargo run --bin web-server
```

## Kiểm tra Services

Sau khi chạy thành công:

### 1. Health Check
```bash
curl http://localhost:3000/api/health
```

Kết quả mong đợi:
```json
{
  "status": "ok",
  "timestamp": 1691234567
}
```

### 2. Đăng ký User
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "admin@example.com",
    "username": "admin",
    "password": "password123",
    "full_name": "Administrator"
  }'
```

### 3. Đăng nhập
```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "admin@example.com",
    "password": "password123"
  }'
```

Lưu lại `access_token` từ response.

### 4. Lấy thông tin user hiện tại
```bash
curl -H "Authorization: Bearer YOUR_ACCESS_TOKEN" \
  http://localhost:3000/api/users/me
```

### 5. Danh sách users
```bash
curl http://localhost:3000/api/users
```

## Development Workflow

### 1. Thay đổi Code
- Sửa file trong `cmd/web-server/` cho HTTP layer
- Sửa file trong `services/users/` cho business logic
- Server sẽ tự động reload khi save (nếu dùng `cargo watch`)

### 2. Cài đặt cargo-watch (optional)
```bash
cargo install cargo-watch
```

### 3. Chạy với auto-reload
```bash
cargo watch -x "run --bin web-server"
```

### 4. Chạy tests
```bash
# Tất cả tests
cargo test

# Tests của service cụ thể
cargo test -p users-service

# Tests với output chi tiết
cargo test -- --nocapture
```

### 5. Format code
```bash
cargo fmt
```

### 6. Lint code
```bash
cargo clippy
```

## Cấu hình Environment

File `.env`:
```env
PORT=3000
DATABASE_URL=postgresql://postgres:password@localhost:5432/web_rs_db
REDIS_URL=redis://localhost:6379
JWT_SECRET=your-super-secret-jwt-key-change-in-production
CORS_ORIGIN=http://localhost:3000
RUST_LOG=debug
```

## Database Migrations

Nếu cài đặt sqlx-cli:

```bash
# Tạo migration mới
cd cmd/web-server
sqlx migrate add create_new_table

# Chạy migrations
sqlx migrate run

# Revert migration
sqlx migrate revert
```

## Troubleshooting

### Port đã được sử dụng
```bash
# Kiểm tra process sử dụng port
netstat -ano | findstr :3000  # Windows
lsof -i :3000                 # Linux/Mac

# Thay đổi port trong .env
PORT=3001
```

### Database connection error
```bash
# Kiểm tra PostgreSQL
docker-compose logs postgres

# Test connection
docker-compose exec postgres psql -U postgres -d web_rs_db
```

### Build errors
```bash
# Clean build
cargo clean
cargo build

# Update dependencies
cargo update
```

## Production Build

```bash
# Build optimized binary
cargo build --release

# Run production binary
./target/release/web-server
```

## Architecture Overview

```
HTTP Request → Handlers (thin) → Services (business logic) → Repository (database)
                    ↓
              Response ← Transform ← Domain Models ← Query Results
```

- **Handlers**: Parse requests, call services, return responses
- **Services**: Business logic, validation, authentication
- **Repository**: Database queries, no business logic
- **Models**: Data structures and DTOs

## Thêm Domain Mới

1. Tạo service crate:
```bash
cargo new services/your-domain --lib
```

2. Thêm vào workspace (`Cargo.toml`):
```toml
members = [
    "cmd/web-server",
    "services/users",
    "services/your-domain",  # ← Thêm dòng này
]
```

3. Implement theo pattern của `users` service

Chúc bạn code vui vẻ! 🦀