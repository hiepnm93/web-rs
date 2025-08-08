-- Add missing user fields
ALTER TABLE users 
ADD COLUMN IF NOT EXISTS full_name VARCHAR(255),
ADD COLUMN IF NOT EXISTS is_verified BOOLEAN DEFAULT false;

-- Create index on is_verified for faster filtering
CREATE INDEX IF NOT EXISTS idx_users_is_verified ON users(is_verified);