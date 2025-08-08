#!/bin/bash

# API Testing Script
BASE_URL="http://localhost:8080/api/v1"

echo "🧪 Testing Web-RS API..."

# Test health check
echo "📊 Testing health check..."
curl -s "$BASE_URL/health" | jq '.'

echo ""
echo "📊 Testing readiness check..."
curl -s "$BASE_URL/health/ready" | jq '.'

# Test user registration
echo ""
echo "👤 Testing user registration..."
REGISTER_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/register" \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "username": "testuser",
    "password": "password123"
  }')

echo "$REGISTER_RESPONSE" | jq '.'

# Extract token from response
TOKEN=$(echo "$REGISTER_RESPONSE" | jq -r '.access_token // empty')

if [ -z "$TOKEN" ]; then
    echo "❌ Registration failed, no token received"
    exit 1
fi

echo "✅ Registration successful, token received"

# Test getting current user
echo ""
echo "👤 Testing get current user..."
curl -s "$BASE_URL/users/me" \
  -H "Authorization: Bearer $TOKEN" | jq '.'

# Test updating current user
echo ""
echo "👤 Testing update current user..."
curl -s -X PUT "$BASE_URL/users/me" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "username": "updated_testuser"
  }' | jq '.'

# Test listing users
echo ""
echo "👥 Testing list users..."
curl -s "$BASE_URL/users?page=1&limit=10" \
  -H "Authorization: Bearer $TOKEN" | jq '.'

# Test logout
echo ""
echo "🚪 Testing logout..."
curl -s -X POST "$BASE_URL/auth/logout" \
  -H "Authorization: Bearer $TOKEN" | jq '.'

echo ""
echo "✅ API testing completed!"
