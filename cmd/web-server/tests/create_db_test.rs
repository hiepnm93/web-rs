#[cfg(test)]
mod tests {
    use sqlx::{PgPool, Row};
    use std::env;

    async fn get_admin_pool() -> PgPool {
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:password@localhost/postgres".to_string());
        
        PgPool::connect(&database_url)
            .await
            .expect("Failed to connect to PostgreSQL server")
    }

    #[tokio::test]
    async fn test_create_database_and_schema() {
        println!("🔧 Setting up web_rs database and schema...");
        
        let admin_pool = get_admin_pool().await;
        
        // 1. Create database if it doesn't exist
        println!("📊 Creating database 'web_rs'...");
        let create_db_result = sqlx::query(
            "SELECT 'CREATE DATABASE web_rs' WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'web_rs')"
        )
        .fetch_optional(&admin_pool)
        .await;
        
        match create_db_result {
            Ok(Some(row)) => {
                let create_sql: String = row.get(0);
                if !create_sql.is_empty() {
                    let _result = sqlx::query("CREATE DATABASE web_rs")
                        .execute(&admin_pool)
                        .await;
                    println!("✓ Database 'web_rs' created");
                }
            }
            Ok(None) => {
                println!("✓ Database 'web_rs' already exists");
            }
            Err(e) => {
                println!("⚠️  Could not check/create database: {}", e);
            }
        }
        
        admin_pool.close().await;
        
        // 2. Now connect to web_rs database and create schema
        println!("🔗 Connecting to web_rs database...");
        let web_rs_url = "postgresql://postgres:password@localhost/web_rs";
        let web_pool = PgPool::connect(web_rs_url)
            .await
            .expect("Failed to connect to web_rs database");
        
        // 3. Create users table
        println!("📋 Creating users table...");
        let create_table_sql = r#"
            CREATE TABLE IF NOT EXISTS users (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                email VARCHAR(255) UNIQUE NOT NULL,
                username VARCHAR(100) UNIQUE NOT NULL,
                password_hash VARCHAR(255) NOT NULL,
                is_active BOOLEAN DEFAULT true,
                created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
                updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
            )
        "#;
        
        sqlx::query(create_table_sql)
            .execute(&web_pool)
            .await
            .expect("Failed to create users table");
        
        // 4. Add missing columns
        println!("➕ Adding missing columns...");
        let add_columns_sql = r#"
            ALTER TABLE users 
            ADD COLUMN IF NOT EXISTS full_name VARCHAR(255),
            ADD COLUMN IF NOT EXISTS is_verified BOOLEAN DEFAULT false
        "#;
        
        sqlx::query(add_columns_sql)
            .execute(&web_pool)
            .await
            .expect("Failed to add missing columns");
        
        // 5. Create indexes
        println!("📇 Creating indexes...");
        let create_indexes = vec![
            "CREATE INDEX IF NOT EXISTS idx_users_email ON users(email)",
            "CREATE INDEX IF NOT EXISTS idx_users_username ON users(username)",
            "CREATE INDEX IF NOT EXISTS idx_users_is_verified ON users(is_verified)",
        ];
        
        for index_sql in create_indexes {
            sqlx::query(index_sql)
                .execute(&web_pool)
                .await
                .expect(&format!("Failed to create index: {}", index_sql));
        }
        
        // 6. Test the schema
        println!("🧪 Testing database schema...");
        let columns_query = r#"
            SELECT column_name, data_type, is_nullable
            FROM information_schema.columns 
            WHERE table_name = 'users' 
            ORDER BY column_name;
        "#;
        
        let rows = sqlx::query(columns_query)
            .fetch_all(&web_pool)
            .await
            .expect("Failed to query table structure");

        println!("📊 Current database schema for 'users' table:");
        let mut found_columns = std::collections::HashMap::new();
        for row in &rows {
            let column_name: String = row.get("column_name");
            let data_type: String = row.get("data_type");
            let is_nullable: String = row.get("is_nullable");
            found_columns.insert(column_name.clone(), data_type.clone());
            println!("  ✓ {} ({}, nullable: {})", column_name, data_type, is_nullable);
        }
        
        // 7. Verify all required columns exist
        let required_columns = vec![
            ("id", "uuid"),
            ("email", "character varying"),
            ("username", "character varying"), 
            ("password_hash", "character varying"),
            ("full_name", "character varying"),
            ("is_active", "boolean"),
            ("is_verified", "boolean"),
            ("created_at", "timestamp with time zone"),
            ("updated_at", "timestamp with time zone"),
        ];
        
        let mut missing_columns = Vec::new();
        for (column, expected_type) in required_columns {
            if let Some(actual_type) = found_columns.get(column) {
                if !actual_type.contains(expected_type) && !expected_type.contains(actual_type) {
                    println!("⚠️  Column {} has type {} but expected {}", column, actual_type, expected_type);
                }
            } else {
                missing_columns.push(column);
                println!("❌ Missing column: {}", column);
            }
        }
        
        if missing_columns.is_empty() {
            println!("🎉 SUCCESS: All required columns exist in the database!");
            
            // 8. Test inserting a user with all fields
            println!("🧪 Testing user insertion with all fields...");
            let insert_query = r#"
                INSERT INTO users (email, username, password_hash, full_name, is_active, is_verified)
                VALUES ($1, $2, $3, $4, $5, $6)
                RETURNING id, email, username, full_name, is_active, is_verified
            "#;
            
            let result = sqlx::query(insert_query)
                .bind("test@example.com")
                .bind("testuser")
                .bind("hashedpassword")
                .bind(Some("Test User"))
                .bind(true)
                .bind(false)
                .fetch_one(&web_pool)
                .await;
            
            match result {
                Ok(row) => {
                    let id: uuid::Uuid = row.get("id");
                    let email: String = row.get("email");
                    let full_name: Option<String> = row.get("full_name");
                    println!("✓ Successfully inserted user: {} ({}) with full_name: {:?}", email, id, full_name);
                    
                    // Clean up test data
                    sqlx::query("DELETE FROM users WHERE id = $1")
                        .bind(id)
                        .execute(&web_pool)
                        .await
                        .expect("Failed to cleanup test data");
                    
                    println!("✓ Test user cleaned up");
                }
                Err(e) => {
                    panic!("❌ Failed to insert test user: {}", e);
                }
            }
            
        } else {
            panic!("❌ Database schema is missing columns: {:?}", missing_columns);
        }
        
        web_pool.close().await;
        println!("🎉 Database setup and testing completed successfully!");
    }
}