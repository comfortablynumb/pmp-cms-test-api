# User CRUD Endpoint Tests
# Tests all user endpoints: create, list, get, update, delete

# Test 1: Create a new user
POST http://localhost:8080/api/v1/user
Content-Type: application/json
{
  "name": "John Doe",
  "email": "john.doe@example.com"
}

HTTP 201
[Captures]
user_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "John Doe"
jsonpath "$.email" == "john.doe@example.com"
jsonpath "$.id" exists
jsonpath "$.created_at" exists
jsonpath "$.updated_at" exists


# Test 2: Create another user for testing list endpoint
POST http://localhost:8080/api/v1/user
Content-Type: application/json
{
  "name": "Jane Smith",
  "email": "jane.smith@example.com"
}

HTTP 201
[Captures]
user2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Jane Smith"
jsonpath "$.email" == "jane.smith@example.com"


# Test 3: List all users
GET http://localhost:8080/api/v1/user

HTTP 200
[Asserts]
jsonpath "$" isCollection
jsonpath "$[*].id" includes {{user_id}}
jsonpath "$[*].id" includes {{user2_id}}


# Test 4: Get specific user by ID
GET http://localhost:8080/api/v1/user/{{user_id}}

HTTP 200
[Asserts]
jsonpath "$.id" == {{user_id}}
jsonpath "$.name" == "John Doe"
jsonpath "$.email" == "john.doe@example.com"


# Test 5: Update user (full update)
PUT http://localhost:8080/api/v1/user/{{user_id}}
Content-Type: application/json
{
  "name": "John Updated",
  "email": "john.updated@example.com"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{user_id}}
jsonpath "$.name" == "John Updated"
jsonpath "$.email" == "john.updated@example.com"


# Test 6: Update user (partial update - name only)
PUT http://localhost:8080/api/v1/user/{{user_id}}
Content-Type: application/json
{
  "name": "John Partial"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{user_id}}
jsonpath "$.name" == "John Partial"
jsonpath "$.email" == "john.updated@example.com"


# Test 7: Update user (partial update - email only)
PUT http://localhost:8080/api/v1/user/{{user_id}}
Content-Type: application/json
{
  "email": "john.partial@example.com"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{user_id}}
jsonpath "$.name" == "John Partial"
jsonpath "$.email" == "john.partial@example.com"


# Test 8: Get non-existent user (should return 404)
GET http://localhost:8080/api/v1/user/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "User not found"


# Test 9: Update non-existent user (should return 404)
PUT http://localhost:8080/api/v1/user/00000000-0000-0000-0000-000000000000
Content-Type: application/json
{
  "name": "Non Existent"
}

HTTP 404
[Asserts]
jsonpath "$.error" == "User not found"


# Test 10: Delete user
DELETE http://localhost:8080/api/v1/user/{{user_id}}

HTTP 204


# Test 11: Verify deleted user no longer exists
GET http://localhost:8080/api/v1/user/{{user_id}}

HTTP 404
[Asserts]
jsonpath "$.error" == "User not found"


# Test 12: Delete non-existent user (should return 404)
DELETE http://localhost:8080/api/v1/user/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "User not found"


# Test 13: Clean up - delete second user
DELETE http://localhost:8080/api/v1/user/{{user2_id}}

HTTP 204
