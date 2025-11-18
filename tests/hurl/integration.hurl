# Integration Tests
# Tests complete workflows involving multiple resources and their relationships

# Setup: Create categories for testing
POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Web Development",
  "slug": "web-dev",
  "description": "Web development tutorials and guides"
}

HTTP 201
[Captures]
web_dev_category_id: jsonpath "$.id"


POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Backend",
  "slug": "backend",
  "description": "Backend development"
}

HTTP 201
[Captures]
backend_category_id: jsonpath "$.id"


POST http://localhost:8080/api/v1/category
Content-Type: application/json
{
  "name": "Frontend",
  "slug": "frontend",
  "description": "Frontend development"
}

HTTP 201
[Captures]
frontend_category_id: jsonpath "$.id"


# Test 1: Create a page with multiple categories
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "Getting Started with Rust Web Development",
  "slug": "rust-web-dev-intro",
  "content": "Learn how to build web applications with Rust using Actix-web",
  "published": true,
  "category_ids": [
    "{{web_dev_category_id}}",
    "{{backend_category_id}}"
  ]
}

HTTP 201
[Captures]
rust_page_id: jsonpath "$.id"
[Asserts]
jsonpath "$.title" == "Getting Started with Rust Web Development"
jsonpath "$.published" == true


# Test 2: Verify page has the associated categories
GET http://localhost:8080/api/v1/page/{{rust_page_id}}

HTTP 200
[Asserts]
jsonpath "$.id" == {{rust_page_id}}
jsonpath "$.categories" isCollection
jsonpath "$.categories" count == 2
jsonpath "$.categories[*]" includes {{web_dev_category_id}}
jsonpath "$.categories[*]" includes {{backend_category_id}}


# Test 3: Verify category shows the associated page
GET http://localhost:8080/api/v1/category/{{web_dev_category_id}}

HTTP 200
[Asserts]
jsonpath "$.id" == {{web_dev_category_id}}
jsonpath "$.pages" isCollection
jsonpath "$.pages[*]" includes {{rust_page_id}}


# Test 4: Create another page with different categories
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "Modern Frontend Development",
  "slug": "modern-frontend",
  "content": "Building modern UIs with React, Vue, and other frameworks",
  "published": true,
  "category_ids": [
    "{{frontend_category_id}}",
    "{{web_dev_category_id}}"
  ]
}

HTTP 201
[Captures]
frontend_page_id: jsonpath "$.id"


# Test 5: Verify web-dev category now has both pages
GET http://localhost:8080/api/v1/category/{{web_dev_category_id}}

HTTP 200
[Asserts]
jsonpath "$.pages" count == 2
jsonpath "$.pages[*]" includes {{rust_page_id}}
jsonpath "$.pages[*]" includes {{frontend_page_id}}


# Test 6: Update page categories (replace with only frontend)
PUT http://localhost:8080/api/v1/page/{{rust_page_id}}
Content-Type: application/json
{
  "category_ids": [
    "{{frontend_category_id}}"
  ]
}

HTTP 200


# Test 7: Verify updated page categories
GET http://localhost:8080/api/v1/page/{{rust_page_id}}

HTTP 200
[Asserts]
jsonpath "$.categories" count == 1
jsonpath "$.categories[*]" includes {{frontend_category_id}}
jsonpath "$.categories[*]" not includes {{backend_category_id}}
jsonpath "$.categories[*]" not includes {{web_dev_category_id}}


# Test 8: Verify backend category no longer has the page
GET http://localhost:8080/api/v1/category/{{backend_category_id}}

HTTP 200
[Asserts]
jsonpath "$.pages" count == 0


# Test 9: Create a page without categories
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "Uncategorized Page",
  "slug": "uncategorized",
  "content": "This page has no categories",
  "published": false
}

HTTP 201
[Captures]
uncategorized_page_id: jsonpath "$.id"


# Test 10: Verify page has no categories
GET http://localhost:8080/api/v1/page/{{uncategorized_page_id}}

HTTP 200
[Asserts]
jsonpath "$.categories" count == 0


# Test 11: Add categories to previously uncategorized page
PUT http://localhost:8080/api/v1/page/{{uncategorized_page_id}}
Content-Type: application/json
{
  "category_ids": [
    "{{backend_category_id}}"
  ]
}

HTTP 200


# Test 12: Verify page now has the category
GET http://localhost:8080/api/v1/page/{{uncategorized_page_id}}

HTTP 200
[Asserts]
jsonpath "$.categories" count == 1
jsonpath "$.categories[*]" includes {{backend_category_id}}


# Test 13: Update page to remove all categories
PUT http://localhost:8080/api/v1/page/{{uncategorized_page_id}}
Content-Type: application/json
{
  "category_ids": []
}

HTTP 200


# Test 14: Verify categories were removed
GET http://localhost:8080/api/v1/page/{{uncategorized_page_id}}

HTTP 200
[Asserts]
jsonpath "$.categories" count == 0


# Test 15: List all pages (should show all created pages)
GET http://localhost:8080/api/v1/page

HTTP 200
[Asserts]
jsonpath "$[*].id" includes {{rust_page_id}}
jsonpath "$[*].id" includes {{frontend_page_id}}
jsonpath "$[*].id" includes {{uncategorized_page_id}}


# Test 16: List all categories
GET http://localhost:8080/api/v1/category

HTTP 200
[Asserts]
jsonpath "$[*].id" includes {{web_dev_category_id}}
jsonpath "$[*].id" includes {{backend_category_id}}
jsonpath "$[*].id" includes {{frontend_category_id}}


# Cleanup: Delete all test data
DELETE http://localhost:8080/api/v1/page/{{rust_page_id}}
HTTP 204

DELETE http://localhost:8080/api/v1/page/{{frontend_page_id}}
HTTP 204

DELETE http://localhost:8080/api/v1/page/{{uncategorized_page_id}}
HTTP 204

DELETE http://localhost:8080/api/v1/category/{{web_dev_category_id}}
HTTP 204

DELETE http://localhost:8080/api/v1/category/{{backend_category_id}}
HTTP 204

DELETE http://localhost:8080/api/v1/category/{{frontend_category_id}}
HTTP 204
