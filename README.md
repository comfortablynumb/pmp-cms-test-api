# pmp-cms-test-api

PMP CMS Test API: A toy CMS service API that serves as a realistic example of an API to test its integration with the rest of the PMP services. Part of Poor Man's Platform ecosystem.

This is a simple CMS API built with Rust, Actix-web, and PostgreSQL, featuring:
- User management (CRUD operations)
- Page management (CRUD operations)
- Category management (CRUD operations)
- Many-to-many relationship between pages and categories
- Health check endpoint

## Prerequisites

- Rust 1.70 or higher
- Docker and Docker Compose (for local development)
- PostgreSQL 16+ (if not using Docker)

## Quick Start

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd pmp-cms-test-api
   ```

2. **Set up environment variables**
   ```bash
   cp .env.example .env
   ```

3. **Start PostgreSQL with Docker Compose**
   ```bash
   docker-compose up -d
   ```

4. **Build and run the application**
   ```bash
   cargo run
   ```

   The API will be available at `http://localhost:8080`

## API Endpoints

### Health Check

- **GET** `/_/health` - Health check endpoint
  - Returns: `200 OK` if healthy, `503 Service Unavailable` if database is down
  - Response:
    ```json
    {
      "status": "ok",
      "database": "healthy"
    }
    ```

### Users

- **POST** `/api/v1/user` - Create a new user
  - Body:
    ```json
    {
      "name": "John Doe",
      "email": "john@example.com"
    }
    ```

- **GET** `/api/v1/user` - List all users

- **GET** `/api/v1/user/{id}` - Get a specific user

- **PUT** `/api/v1/user/{id}` - Update a user
  - Body (all fields optional):
    ```json
    {
      "name": "Jane Doe",
      "email": "jane@example.com"
    }
    ```

- **DELETE** `/api/v1/user/{id}` - Delete a user

### Pages

- **POST** `/api/v1/page` - Create a new page
  - Body:
    ```json
    {
      "title": "My First Page",
      "slug": "my-first-page",
      "content": "This is the content of my page",
      "published": true,
      "category_ids": ["uuid1", "uuid2"]
    }
    ```

- **GET** `/api/v1/page` - List all pages

- **GET** `/api/v1/page/{id}` - Get a specific page (includes associated category IDs)

- **PUT** `/api/v1/page/{id}` - Update a page
  - Body (all fields optional):
    ```json
    {
      "title": "Updated Title",
      "slug": "updated-slug",
      "content": "Updated content",
      "published": false,
      "category_ids": ["uuid1"]
    }
    ```

- **DELETE** `/api/v1/page/{id}` - Delete a page

### Categories

- **POST** `/api/v1/category` - Create a new category
  - Body:
    ```json
    {
      "name": "Technology",
      "slug": "technology",
      "description": "Tech-related content"
    }
    ```

- **GET** `/api/v1/category` - List all categories

- **GET** `/api/v1/category/{id}` - Get a specific category (includes associated page IDs)

- **PUT** `/api/v1/category/{id}` - Update a category
  - Body (all fields optional):
    ```json
    {
      "name": "Tech",
      "slug": "tech",
      "description": "Updated description"
    }
    ```

- **DELETE** `/api/v1/category/{id}` - Delete a category

## Database Schema

### Users Table
- `id` (UUID, Primary Key)
- `name` (VARCHAR(255))
- `email` (VARCHAR(255), Unique)
- `created_at` (TIMESTAMPTZ)
- `updated_at` (TIMESTAMPTZ)

### Pages Table
- `id` (UUID, Primary Key)
- `title` (VARCHAR(500))
- `slug` (VARCHAR(500), Unique)
- `content` (TEXT)
- `published` (BOOLEAN)
- `created_at` (TIMESTAMPTZ)
- `updated_at` (TIMESTAMPTZ)

### Categories Table
- `id` (UUID, Primary Key)
- `name` (VARCHAR(255))
- `slug` (VARCHAR(255), Unique)
- `description` (TEXT, Nullable)
- `created_at` (TIMESTAMPTZ)
- `updated_at` (TIMESTAMPTZ)

### Page_Categories Table (Junction Table)
- `page_id` (UUID, Foreign Key to Pages)
- `category_id` (UUID, Foreign Key to Categories)
- `created_at` (TIMESTAMPTZ)
- Primary Key: (page_id, category_id)

## Development

### Running Tests
```bash
cargo test
```

### Building for Production
```bash
cargo build --release
```

### Database Migrations

Migrations are run automatically on application startup. Migration files are located in the `migrations/` directory.

To create a new migration manually:
```bash
sqlx migrate add <migration_name>
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | PostgreSQL connection string | Required |
| `HOST` | Server bind address | `0.0.0.0` |
| `PORT` | Server port | `8080` |
| `RUST_LOG` | Logging level | `info` |

## Project Structure

```
├── migrations/           # Database migrations
├── src/
│   ├── db/              # Database connection
│   ├── handlers/        # Request handlers
│   │   ├── health.rs    # Health check
│   │   ├── user.rs      # User CRUD
│   │   ├── page.rs      # Page CRUD
│   │   └── category.rs  # Category CRUD
│   ├── models/          # Data models
│   │   ├── user.rs
│   │   ├── page.rs
│   │   └── category.rs
│   ├── routes/          # Route configuration
│   └── main.rs          # Application entry point
├── .env.example         # Example environment variables
├── docker-compose.yml   # PostgreSQL container
└── Cargo.toml          # Rust dependencies
```

## License

See LICENSE file for details.
