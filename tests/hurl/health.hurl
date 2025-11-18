# Health Check Endpoint Tests
# Tests the health check endpoint to ensure the API and database are running

# Test 1: Health check should return 200 OK when database is healthy
GET http://localhost:8080/_/health

HTTP 200
[Asserts]
jsonpath "$.status" == "ok"
jsonpath "$.database" == "healthy"
