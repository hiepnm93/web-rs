#[cfg(test)]
mod tests {
    use sqlx::{PgPool, Row};
    use std::env;

    async fn get_test_pool() -> PgPool {
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:password@localhost/web_rs".to_string());
        
        PgPool::connect(&database_url)
            .await
            .expect("Failed to connect to database")
    }

    #[tokio::test]
    async fn test_missing_columns_error() {
        let pool = get_test_pool().await;
        
        // Try to insert a user with full_name - this should fail if column doesn't exist
        let insert_query = r#"
            INSERT INTO users (email, username, password_hash, full_name, is_active, is_verified)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
        "#;
        
        let result = sqlx::query(insert_query)
            .bind("test@example.com")
            .bind("testuser")
            .bind("hashedpassword")
            .bind(Some("Test User"))
            .bind(true)
            .bind(false)
            .fetch_one(&pool)
            .await;
        
        match result {
            Ok(_) => {
                println!("SUCCESS: All columns exist in database");
                // Clean up test data
                sqlx::query("DELETE FROM users WHERE email = $1")
                    .bind("test@example.com")
                    .execute(&pool)
                    .await
                    .ok();
            }
            Err(e) => {
                let error_msg = e.to_string();
                if error_msg.contains("full_name") && error_msg.contains("does not exist") {
                    panic!("MISSING COLUMN: full_name column does not exist. Run migration: migrations/002_add_user_fields.sql");
                } else if error_msg.contains("is_verified") && error_msg.contains("does not exist") {
                    panic!("MISSING COLUMN: is_verified column does not exist. Run migration: migrations/002_add_user_fields.sql");
                } else {
                    panic!("UNEXPECTED ERROR: {}", error_msg);
                }
            }
        }
        
        pool.close().await;
    }

    #[tokio::test]
    async fn test_database_schema() {
        let pool = get_test_pool().await;
        
        // Check what columns actually exist
        let columns_query = r#"
            SELECT column_name, data_type, is_nullable
            FROM information_schema.columns 
            WHERE table_name = 'users' 
            ORDER BY column_name;
        "#;
        
        let rows = sqlx::query(columns_query)
            .fetch_all(&pool)
            .await
            .expect("Failed to query table structure");

        println!("Current database schema for 'users' table:");
        for row in rows {
            let column_name: String = row.get("column_name");
            let data_type: String = row.get("data_type");
            let is_nullable: String = row.get("is_nullable");
            println!("  - {} ({}, nullable: {})", column_name, data_type, is_nullable);
        }

        // Check what columns are missing
        let required_columns = vec!["full_name", "is_verified"];
        let existing_query = r#"
            SELECT column_name
            FROM information_schema.columns 
            WHERE table_name = 'users' AND column_name = ANY($1);
        "#;
        
        let existing_rows = sqlx::query(existing_query)
            .bind(&required_columns)
            .fetch_all(&pool)
            .await
            .expect("Failed to check existing columns");
        
        let existing_columns: Vec<String> = existing_rows.iter()
            .map(|row| row.get::<String, _>("column_name"))
            .collect();
        
        let missing_columns: Vec<&str> = required_columns.iter()
            .filter(|col| !existing_columns.contains(&col.to_string()))
            .copied()
            .collect();
        
        if !missing_columns.is_empty() {
            println!("MISSING COLUMNS: {:?}", missing_columns);
            println!("Run this command to fix:");
            println!("  sqlx migrate run --database-url=\"postgresql://postgres:password@localhost/web_rs\"");
            panic!("Database schema is missing columns: {:?}", missing_columns);
        } else {
            println!("✓ All required columns exist");
        }
        
        pool.close().await;
    }
}