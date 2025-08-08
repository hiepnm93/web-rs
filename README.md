# Web-RS

Một dịch vụ web Rust sẵn sàng cho production theo mô hình kiến trúc phân lớp với Axum, SQLx và PostgreSQL.

## Tổng quan Kiến trúc

Dự án này tuân theo **kiến trúc 3 lớp** lấy cảm hứng từ [phương pháp của Sylvain Kerkour](https://kerkour.com/rust-web-services-architecture) để xây dựng các dịch vụ web cỡ vừa:

```
┌─────────────────────────────────────────────────┐
│                   Lớp HTTP                       │
│         (Axum handlers - lớp mỏng)               │
├─────────────────────────────────────────────────┤
│                 Lớp Service                      │
│    (Business logic, validation, auth checks)     │
├─────────────────────────────────────────────────┤
│               Lớp Repository                     │
│           (Chỉ chứa database queries)            │
└─────────────────────────────────────────────────┘
```

### Nguyên tắc Chính

- **Phân tách trách nhiệm**: Mỗi lớp chỉ có một trách nhiệm duy nhất
- **Hướng phụ thuộc**: Các lớp chỉ giao tiếp với lớp liền kề
- **Lớp HTTP mỏng**: Handler chỉ parse request và trả về response
- **Cô lập Business Logic**: Tất cả business rules nằm trong lớp service
- **Đóng gói Query**: Database queries được cô lập trong repository

## Cấu trúc Dự án

```
web-rs/
├── Cargo.toml                 # Cấu hình workspace
├── cmd/
│   └── web-server/           # Binary ứng dụng chính
│       ├── Cargo.toml
│       ├── main.rs           # Entry point
│       ├── server.rs         # Thiết lập server
│       ├── config.rs         # Cấu hình
│       ├── state.rs          # Application state
│       ├── handlers/         # HTTP handlers (lớp mỏng)
│       │   ├── users.rs
│       │   ├── auth.rs
│       │   └── health.rs
│       ├── middleware/       # HTTP middleware
│       │   ├── auth.rs
│       │   └── cors.rs
│       └── migrations/       # Database migrations
│
├── services/
│   └── users/               # User domain service
│       ├── Cargo.toml
│       └── src/
│           ├── model.rs     # Domain models và DTOs
│           ├── errors.rs    # Lỗi theo domain
│           ├── service.rs   # Service entry point
│           ├── service/     # Triển khai business logic
│           │   ├── create_user.rs
│           │   ├── get_user.rs
│           │   ├── update_user.rs
│           │   ├── delete_user.rs
│           │   ├── login.rs
│           │   └── logout.rs
│           ├── repository.rs      # Repository trait
│           └── repository/        # Database queries
│               ├── users.rs
│               └── sessions.rs
│
└── libs/                    # Thư viện dùng chung (tương lai)
    ├── mailer/             # Dịch vụ email
    ├── queue/              # Job queue
    └── cache/              # Tiện ích caching
```

## Tính năng

- **Web Framework**: [Axum](https://github.com/tokio-rs/axum) cho dịch vụ web async tiện dụng
- **Database**: PostgreSQL với [SQLx](https://github.com/launchbadge/sqlx) cho compile-time checked queries
- **Xác thực**: JWT-based auth với Argon2 password hashing
- **Cấu trúc Workspace**: Thiết kế module với các crate riêng biệt
- **Type Safety**: Tận dụng hệ thống type của Rust
- **Xử lý lỗi**: Các loại lỗi toàn diện theo domain
- **Hỗ trợ Docker**: Sẵn sàng containerization

## Bắt đầu Nhanh

### Yêu cầu

- Rust 1.75+
- PostgreSQL 15+
- Docker & Docker Compose (tùy chọn)

### Phát triển Local

1. Clone và cài đặt:
```bash
git clone <repository-url>
cd web-rs
```

2. Khởi động PostgreSQL (sử dụng Docker):
```bash
docker-compose up -d postgres
```

3. Cấu hình biến môi trường:
```bash
cp .env.example .env
# Chỉnh sửa .env với cấu hình của bạn
```

4. Chạy server:
```bash
cargo run --bin web-server
```

Server sẽ chạy tại `http://localhost:3000`

### Sử dụng Docker Compose

```bash
docker-compose up -d
```

Lệnh này khởi động:
- PostgreSQL trên cổng 5432
- Redis trên cổng 6379
- Web server trên cổng 3000

## API Endpoints

### Xác thực
- `POST /api/auth/register` - Đăng ký người dùng mới
- `POST /api/auth/login` - Đăng nhập
- `POST /api/auth/logout` - Đăng xuất

### Người dùng
- `GET /api/users` - Danh sách người dùng (phân trang)
- `GET /api/users/:id` - Lấy thông tin người dùng theo ID
- `GET /api/users/me` - Lấy thông tin người dùng hiện tại
- `PUT /api/users/:id` - Cập nhật người dùng
- `DELETE /api/users/:id` - Xóa người dùng

### Health Check
- `GET /api/health` - Kiểm tra sức khỏe hệ thống

## Cấu hình

Biến môi trường (file `.env`):

```env
PORT=3000
DATABASE_URL=postgres://postgres:postgres@localhost/web_rs
REDIS_URL=redis://localhost:6379
JWT_SECRET=your-secret-key-change-in-production
CORS_ORIGIN=http://localhost:3000
```

## Hướng dẫn Phát triển

### Thêm Domain Mới

1. Tạo service crate:
```bash
cargo new services/your-domain --lib
```

2. Định nghĩa models trong `model.rs`
3. Tạo repository cho database queries
4. Triển khai lớp service với business logic
5. Thêm HTTP handlers mỏng trong `cmd/web-server/handlers/`

### Database Migrations

Migrations nằm trong `cmd/web-server/migrations/`:

```bash
# Chạy migrations
cd cmd/web-server
sqlx migrate run

# Tạo migration mới
sqlx migrate add your_migration_name
```

### Testing

```bash
# Chạy tất cả tests
cargo test

# Chạy tests của service cụ thể
cargo test -p users-service

# Chạy với coverage
cargo tarpaulin
```

## Lợi ích của Kiến trúc

### 1. Khả năng Bảo trì
- Phân tách trách nhiệm rõ ràng
- Dễ dàng tìm và sửa đổi code
- Patterns nhất quán giữa các domain

### 2. Khả năng Test
- Lớp service có thể test mà không cần HTTP
- Lớp repository có thể test với test database
- Dễ dàng tạo mock implementations

### 3. Khả năng Mở rộng
- Services có thể tách thành microservices
- Dễ dàng thêm domain mới
- Ranh giới phụ thuộc rõ ràng

### 4. Độ tin cậy
- Type-safe database queries
- Xử lý lỗi toàn diện
- Không có null pointer exceptions

## Cân nhắc cho Production

### Bảo mật
- Sử dụng JWT secrets mạnh
- Bật TLS/HTTPS
- Cấu hình CORS đúng cách
- Dùng biến môi trường cho secrets
- Cập nhật bảo mật thường xuyên

### Hiệu năng
- Database connection pooling
- Thêm lớp caching (Redis)
- Sử dụng indexes cho các cột query thường xuyên
- Cân nhắc read replicas để scale

### Giám sát
- Thêm structured logging với `tracing`
- Thu thập metrics (Prometheus)
- Health check endpoints
- Theo dõi lỗi (Sentry)

## Đóng góp

1. Fork repository
2. Tạo feature branch
3. Tuân theo patterns hiện có
4. Thêm tests
5. Gửi pull request

## Giấy phép

MIT License - xem file LICENSE để biết chi tiết

## Tài liệu Tham khảo

- [Architecting Web Services in Rust](https://kerkour.com/rust-web-services-architecture)
- [Axum Documentation](https://docs.rs/axum)
- [SQLx Documentation](https://docs.rs/sqlx)
- [The Rust Book](https://doc.rust-lang.org/book/)