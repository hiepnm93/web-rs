# 🚀 Quick Start - Chạy Project

## ✅ Infrastructure đã sẵn sàng!

PostgreSQL và Redis đang chạy:
- **PostgreSQL**: localhost:5432
- **Redis**: localhost:6379

## 🎯 Chạy Backend Local

### 1. Kiểm tra Rust
```bash
rustc --version
cargo --version
```

Nếu chưa có Rust: https://rustup.rs/

### 2. Chạy Server
```bash
# Trong thư mục web-rs/
cargo run --bin web-server
```

### 3. Test API
```bash
# Health check
curl http://localhost:3000/api/health

# Đăng ký user
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "admin@example.com", 
    "username": "admin",
    "password": "password123",
    "full_name": "Administrator"
  }'

# Đăng nhập
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "admin@example.com",
    "password": "password123"
  }'
```

## 🔧 Development Commands

```bash
# Auto-reload khi code thay đổi
cargo install cargo-watch
cargo watch -x "run --bin web-server"

# Format code
cargo fmt

# Check lỗi
cargo clippy

# Run tests
cargo test
```

## 📁 Kiến trúc Project

```
web-rs/
├── cmd/web-server/          # 🌐 HTTP Layer
│   ├── handlers/            #   - Thin handlers
│   ├── middleware/          #   - Auth, CORS
│   └── main.rs              #   - Entry point
├── services/users/          # 🏢 Business Logic
│   ├── service/             #   - Create, login, etc
│   └── repository/          #   - Database queries
└── .env                     # 🔧 Configuration
```

## ⚡ Fast Development

1. **Chỉnh sửa handlers**: `cmd/web-server/handlers/`
2. **Chỉnh sửa business logic**: `services/users/service/`
3. **Chỉnh sửa database queries**: `services/users/repository/`
4. Server tự động reload với `cargo watch`

## 🐛 Troubleshooting

### Port đã sử dụng
```bash
# Thay đổi port trong .env
PORT=3001
```

### Database connection error
```bash
# Check PostgreSQL
docker-compose -f docker-compose.dev.yml ps

# Xem logs
docker-compose -f docker-compose.dev.yml logs postgres
```

### Build errors
```bash
cargo clean
cargo build
```

## 🎉 Ready to Code!

Infrastructure ✅ → Backend Local ✅ → Start Developing! 🚀