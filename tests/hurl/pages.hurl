# Page CRUD Endpoint Tests
# Tests all page endpoints: create, list, get, update, delete

# Test 1: Create a new page (unpublished, no categories)
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "My First Page",
  "slug": "my-first-page",
  "content": "This is the content of my first page.",
  "published": false
}

HTTP 201
[Captures]
page_id: jsonpath "$.id"
[Asserts]
jsonpath "$.title" == "My First Page"
jsonpath "$.slug" == "my-first-page"
jsonpath "$.content" == "This is the content of my first page."
jsonpath "$.published" == false
jsonpath "$.id" exists
jsonpath "$.created_at" exists
jsonpath "$.updated_at" exists


# Test 2: Create a published page
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "Published Page",
  "slug": "published-page",
  "content": "This page is published.",
  "published": true
}

HTTP 201
[Captures]
page2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.title" == "Published Page"
jsonpath "$.published" == true


# Test 3: Create a page without published field (should default to false)
POST http://localhost:8080/api/v1/page
Content-Type: application/json
{
  "title": "Default Page",
  "slug": "default-page",
  "content": "This page has default published status."
}

HTTP 201
[Captures]
page3_id: jsonpath "$.id"
[Asserts]
jsonpath "$.published" == false


# Test 4: List all pages
GET http://localhost:8080/api/v1/page

HTTP 200
[Asserts]
jsonpath "$" isCollection
jsonpath "$[*].id" includes {{page_id}}
jsonpath "$[*].id" includes {{page2_id}}
jsonpath "$[*].id" includes {{page3_id}}


# Test 5: Get specific page by ID
GET http://localhost:8080/api/v1/page/{{page_id}}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.title" == "My First Page"
jsonpath "$.slug" == "my-first-page"
jsonpath "$.content" == "This is the content of my first page."
jsonpath "$.published" == false
jsonpath "$.categories" exists
jsonpath "$.categories" isCollection


# Test 6: Update page (full update)
PUT http://localhost:8080/api/v1/page/{{page_id}}
Content-Type: application/json
{
  "title": "Updated First Page",
  "slug": "updated-first-page",
  "content": "This is the updated content.",
  "published": true
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.title" == "Updated First Page"
jsonpath "$.slug" == "updated-first-page"
jsonpath "$.content" == "This is the updated content."
jsonpath "$.published" == true


# Test 7: Update page (partial update - title only)
PUT http://localhost:8080/api/v1/page/{{page_id}}
Content-Type: application/json
{
  "title": "Partially Updated Title"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.title" == "Partially Updated Title"
jsonpath "$.slug" == "updated-first-page"
jsonpath "$.content" == "This is the updated content."


# Test 8: Update page (partial update - content only)
PUT http://localhost:8080/api/v1/page/{{page_id}}
Content-Type: application/json
{
  "content": "New content only"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.content" == "New content only"


# Test 9: Update page (partial update - published status only)
PUT http://localhost:8080/api/v1/page/{{page_id}}
Content-Type: application/json
{
  "published": false
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.published" == false


# Test 10: Update page (partial update - slug only)
PUT http://localhost:8080/api/v1/page/{{page_id}}
Content-Type: application/json
{
  "slug": "final-slug"
}

HTTP 200
[Asserts]
jsonpath "$.id" == {{page_id}}
jsonpath "$.slug" == "final-slug"


# Test 11: Get non-existent page (should return 404)
GET http://localhost:8080/api/v1/page/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "Page not found"


# Test 12: Update non-existent page (should return 404)
PUT http://localhost:8080/api/v1/page/00000000-0000-0000-0000-000000000000
Content-Type: application/json
{
  "title": "Non Existent"
}

HTTP 404
[Asserts]
jsonpath "$.error" == "Page not found"


# Test 13: Delete page
DELETE http://localhost:8080/api/v1/page/{{page_id}}

HTTP 204


# Test 14: Verify deleted page no longer exists
GET http://localhost:8080/api/v1/page/{{page_id}}

HTTP 404
[Asserts]
jsonpath "$.error" == "Page not found"


# Test 15: Delete non-existent page (should return 404)
DELETE http://localhost:8080/api/v1/page/00000000-0000-0000-0000-000000000000

HTTP 404
[Asserts]
jsonpath "$.error" == "Page not found"


# Test 16: Clean up - delete second page
DELETE http://localhost:8080/api/v1/page/{{page2_id}}

HTTP 204


# Test 17: Clean up - delete third page
DELETE http://localhost:8080/api/v1/page/{{page3_id}}

HTTP 204
