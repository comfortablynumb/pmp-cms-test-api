# Category CRUD Endpoint Tests
# Tests all category endpoints: create, list, get, update, delete

# Test 1: Create a new category with description
POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Technology",
  "slug": "technology",
  "description": "All about technology"
}

HTTP 201
[Captures]
category_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Technology"
jsonpath "$.slug" == "technology"
jsonpath "$.description" == "All about technology"
jsonpath "$.id" exists
jsonpath "$.created_at" exists
jsonpath "$.updated_at" exists


# Test 2: Create a category without description
POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Science",
  "slug": "science"
}

HTTP 201
[Captures]
category2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Science"
jsonpath "$.slug" == "science"
jsonpath "$.description" == null


# Test 3: Create another category for testing
POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Arts",
  "slug": "arts",
  "description": "Creative arts and culture"
}

HTTP 201
[Captures]
category3_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Arts"


# Test 4: List all categories
GET http://localhost:8080/api/v1/category

HTTP 200
[Asserts]
jsonpath "$" isCollection
jsonpath "$[*].id" includes {{category_id}}
jsonpath "$[*].id" includes {{category2_id}}
jsonpath "$[*].id" includes {{category3_id}}


# Test 5: Get specific category by ID
GET http://localhost:8080/api/v1/category/{{category_id}}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.name" == "Technology"
jsonpath "$.slug" == "technology"
jsonpath "$.description" == "All about technology"
jsonpath "$.pages" exists
jsonpath "$.pages" isCollection


# Test 6: Update category (full update)
PUT http://localhost:8080/api/v1/category/{{category_id}}
Content-Type: application/json
{
  "name": "Updated Technology",
  "slug": "updated-technology",
  "description": "Updated description for technology"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.name" == "Updated Technology"
jsonpath "$.slug" == "updated-technology"
jsonpath "$.description" == "Updated description for technology"


# Test 7: Update category (partial update - name only)
PUT http://localhost:8080/api/v1/category/{{category_id}}
Content-Type: application/json
{
  "name": "Tech Only Name"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.name" == "Tech Only Name"
jsonpath "$.slug" == "updated-technology"
jsonpath "$.description" == "Updated description for technology"


# Test 8: Update category (partial update - slug only)
PUT http://localhost:8080/api/v1/category/{{category_id}}
Content-Type: application/json
{
  "slug": "tech-slug-only"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.name" == "Tech Only Name"
jsonpath "$.slug" == "tech-slug-only"


# Test 9: Update category (partial update - description only)
PUT http://localhost:8080/api/v1/category/{{category_id}}
Content-Type: application/json
{
  "description": "New description only"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.description" == "New description only"


# Test 10: Update category - set description to null
PUT http://localhost:8080/api/v1/category/{{category_id}}
Content-Type: application/json
{
  "description": null
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{category_id}}
jsonpath "$.description" == null


# Test 11: Get non-existent category (should return 404)
GET http://localhost:8080/api/v1/category/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "Category not found"


# Test 12: Update non-existent category (should return 404)
PUT http://localhost:8080/api/v1/category/00000000-0000-0000-0000-000000000000
Content-Type: application/json
{
  "name": "Non Existent"
}

HTTP 404
[Asserts]
jsonpath "$.error" == "Category not found"


# Test 13: Delete category
DELETE http://localhost:8080/api/v1/category/{{category_id}}

HTTP 204


# Test 14: Verify deleted category no longer exists
GET http://localhost:8080/api/v1/category/{{category_id}}

HTTP 404
[Asserts]
jsonpath "$.error" == "Category not found"


# Test 15: Delete non-existent category (should return 404)
DELETE http://localhost:8080/api/v1/category/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "Category not found"


# Test 16: Clean up - delete second category
DELETE http://localhost:8080/api/v1/category/{{category2_id}}

HTTP 204


# Test 17: Clean up - delete third category
DELETE http://localhost:8080/api/v1/category/{{category3_id}}

HTTP 204
