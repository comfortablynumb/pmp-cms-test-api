# Hurl Endpoint Tests

This directory contains [Hurl](https://hurl.dev/) tests for all API endpoints in the PMP CMS Test API.

## What is Hurl?

Hurl is a command-line tool that runs HTTP requests defined in a simple plain text format. It's designed for testing HTTP endpoints, REST APIs, and GraphQL queries.

## Installation

### macOS
```bash
brew install hurl
```

### Linux
```bash
# Using snap
sudo snap install hurl

# Or download from releases
curl -LO https://github.com/Orange-OpenSource/hurl/releases/download/4.3.0/hurl_4.3.0_amd64.deb
sudo dpkg -i hurl_4.3.0_amd64.deb
```

### Windows
```bash
# Using Chocolatey
choco install hurl

# Or using Scoop
scoop install hurl
```

For other installation methods, see the [official documentation](https://hurl.dev/docs/installation.html).

## Test Files

- **health.hurl** - Health check endpoint test
- **users.hurl** - Complete CRUD tests for user endpoints
- **pages.hurl** - Complete CRUD tests for page endpoints
- **categories.hurl** - Complete CRUD tests for category endpoints
- **integration.hurl** - Integration tests covering page-category relationships

## Prerequisites

Before running the tests, ensure:

1. The API server is running on `http://localhost:8080`
2. The database is set up and migrations have been run
3. The database is clean or in a known state (tests create and clean up their own data)

## Starting the API Server

```bash
# Copy the example environment file
cp .env.example .env

# Start the database with Docker Compose
docker-compose up -d

# Run database migrations
cargo install sqlx-cli --no-default-features --features postgres
sqlx migrate run

# Start the API server
cargo run
```

The server should now be running on `http://localhost:8080`.

## Running the Tests

### Run all tests
```bash
# From the project root
hurl --test tests/hurl/*.hurl

# Or from the tests/hurl directory
cd tests/hurl
hurl --test *.hurl
```

### Run individual test files
```bash
# Health check
hurl --test tests/hurl/health.hurl

# User endpoints
hurl --test tests/hurl/users.hurl

# Page endpoints
hurl --test tests/hurl/pages.hurl

# Category endpoints
hurl --test tests/hurl/categories.hurl

# Integration tests
hurl --test tests/hurl/integration.hurl
```

### Run with verbose output
```bash
hurl --test --verbose tests/hurl/*.hurl
```

### Run with very verbose output (shows request/response details)
```bash
hurl --test --very-verbose tests/hurl/*.hurl
```

### Run and output results in different formats
```bash
# JSON output
hurl --test --report-json tests/hurl/*.hurl

# HTML output
hurl --test --report-html output tests/hurl/*.hurl

# JUnit XML output (for CI/CD)
hurl --test --report-junit report.xml tests/hurl/*.hurl
```

## Test Coverage

The test suite covers:

### Health Check
- Database connectivity check
- Service health status

### User Endpoints
- Create user (POST /api/v1/user)
- List users (GET /api/v1/user)
- Get user by ID (GET /api/v1/user/{id})
- Update user - full and partial (PUT /api/v1/user/{id})
- Delete user (DELETE /api/v1/user/{id})
- Error cases (404 for non-existent users)

### Page Endpoints
- Create page with various options (POST /api/v1/page)
- List pages (GET /api/v1/page)
- Get page by ID with categories (GET /api/v1/page/{id})
- Update page - full and partial (PUT /api/v1/page/{id})
- Delete page (DELETE /api/v1/page/{id})
- Published/unpublished status
- Error cases (404 for non-existent pages)

### Category Endpoints
- Create category (POST /api/v1/category)
- List categories (GET /api/v1/category)
- Get category by ID with pages (GET /api/v1/category/{id})
- Update category - full and partial (PUT /api/v1/category/{id})
- Delete category (DELETE /api/v1/category/{id})
- Optional description field
- Error cases (404 for non-existent categories)

### Integration Tests
- Creating pages with multiple categories
- Updating page categories
- Verifying bidirectional relationships (pages ↔ categories)
- Adding and removing category associations
- Complete workflow scenarios

## CI/CD Integration

You can integrate these tests into your CI/CD pipeline:

```yaml
# Example GitHub Actions workflow
- name: Install Hurl
  run: |
    curl -LO https://github.com/Orange-OpenSource/hurl/releases/download/4.3.0/hurl_4.3.0_amd64.deb
    sudo dpkg -i hurl_4.3.0_amd64.deb

- name: Run Hurl Tests
  run: |
    hurl --test --report-junit test-results.xml tests/hurl/*.hurl

- name: Publish Test Results
  uses: EnricoMi/publish-unit-test-result-action@v2
  if: always()
  with:
    files: test-results.xml
```

## Troubleshooting

### Connection refused errors
- Ensure the API server is running on port 8080
- Check if the database is running and accessible

### Test failures due to existing data
- The tests create and clean up their own data
- If cleanup fails, you may need to reset the database
- Run `sqlx database reset` to recreate the database

### UUID-related errors
- Ensure you're using valid UUID v4 format
- The tests use captured UUIDs from creation responses

## Writing New Tests

When adding new endpoints, follow the existing patterns:

1. Start with a descriptive comment
2. Capture IDs from creation responses
3. Test happy paths first
4. Test error cases (404, validation errors)
5. Clean up created resources at the end
6. Use meaningful assertions

Example:
```hurl
# Test: Create a new resource
POST http://localhost:8080/api/v1/resource
Content-Type: application/json
{
  "name": "Test Resource"
}

HTTP 201
[Captures]
resource_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Test Resource"
```

## Additional Resources

- [Hurl Documentation](https://hurl.dev/docs/manual.html)
- [Hurl Tutorial](https://hurl.dev/docs/tutorial/your-first-hurl-file.html)
- [Hurl Samples](https://hurl.dev/docs/samples.html)
