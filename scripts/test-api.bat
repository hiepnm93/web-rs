@echo off
setlocal enabledelayedexpansion

REM API Testing Script for Windows
set BASE_URL=http://localhost:8080/api/v1

echo 🧪 Testing Web-RS API...

REM Test health check
echo 📊 Testing health check...
curl -s "%BASE_URL%/health"
echo.

echo 📊 Testing readiness check...
curl -s "%BASE_URL%/health/ready"
echo.

REM Test user registration
echo.
echo 👤 Testing user registration...
curl -s -X POST "%BASE_URL%/auth/register" ^
  -H "Content-Type: application/json" ^
  -d "{\"email\": \"test@example.com\", \"username\": \"testuser\", \"password\": \"password123\"}" > temp_response.json

type temp_response.json
echo.

REM Note: For Windows batch, extracting JSON tokens is complex
REM You would typically use PowerShell or jq for Windows for this
echo Note: Use the token from the registration response for subsequent requests

REM Cleanup
del temp_response.json

echo.
echo ✅ Basic API testing completed!
echo For full testing with token extraction, consider using PowerShell or install jq for Windows
