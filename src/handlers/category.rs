use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{Category, CreateCategoryRequest, UpdateCategoryRequest};

pub async fn create_category(
    pool: web::Data<PgPool>,
    category_data: web::Json<CreateCategoryRequest>,
) -> impl Responder {
    let result = sqlx::query_as::<_, Category>(
        r#"
        INSERT INTO categories (name, slug, description)
        VALUES ($1, $2, $3)
        RETURNING id, name, slug, description, created_at, updated_at
        "#,
    )
    .bind(&category_data.name)
    .bind(&category_data.slug)
    .bind(&category_data.description)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(category) => HttpResponse::Created().json(category),
        Err(e) => {
            log::error!("Failed to create category: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create category"
            }))
        }
    }
}

pub async fn list_categories(pool: web::Data<PgPool>) -> impl Responder {
    let result = sqlx::query_as::<_, Category>(
        r#"
        SELECT id, name, slug, description, created_at, updated_at
        FROM categories
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(categories) => HttpResponse::Ok().json(categories),
        Err(e) => {
            log::error!("Failed to fetch categories: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch categories"
            }))
        }
    }
}

pub async fn get_category(
    pool: web::Data<PgPool>,
    category_id: web::Path<Uuid>,
) -> impl Responder {
    let category_id = category_id.into_inner();

    let category_result = sqlx::query_as::<_, Category>(
        r#"
        SELECT id, name, slug, description, created_at, updated_at
        FROM categories
        WHERE id = $1
        "#,
    )
    .bind(category_id)
    .fetch_one(pool.get_ref())
    .await;

    let category = match category_result {
        Ok(category) => category,
        Err(sqlx::Error::RowNotFound) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Category not found"
            }));
        }
        Err(e) => {
            log::error!("Failed to fetch category: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch category"
            }));
        }
    };

    // Fetch associated pages
    let pages_result = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT page_id
        FROM page_categories
        WHERE category_id = $1
        "#,
    )
    .bind(category_id)
    .fetch_all(pool.get_ref())
    .await;

    let pages = match pages_result {
        Ok(pgs) => pgs,
        Err(e) => {
            log::error!("Failed to fetch category pages: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch category"
            }));
        }
    };

    HttpResponse::Ok().json(serde_json::json!({
        "id": category.id,
        "name": category.name,
        "slug": category.slug,
        "description": category.description,
        "created_at": category.created_at,
        "updated_at": category.updated_at,
        "pages": pages,
    }))
}

pub async fn update_category(
    pool: web::Data<PgPool>,
    category_id: web::Path<Uuid>,
    category_data: web::Json<UpdateCategoryRequest>,
) -> impl Responder {
    let category_id = category_id.into_inner();

    // Check if category exists
    let exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM categories WHERE id = $1)")
            .bind(category_id)
            .fetch_one(pool.get_ref())
            .await;

    match exists {
        Ok(false) | Err(sqlx::Error::RowNotFound) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Category not found"
            }));
        }
        Err(e) => {
            log::error!("Failed to check category existence: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update category"
            }));
        }
        Ok(true) => {}
    }

    // Build dynamic update query
    let mut query = String::from("UPDATE categories SET updated_at = NOW()");
    let mut params: Vec<String> = Vec::new();
    let mut param_count = 1;

    if let Some(name) = &category_data.name {
        params.push(format!("name = ${}", param_count));
        param_count += 1;
    }

    if let Some(slug) = &category_data.slug {
        params.push(format!("slug = ${}", param_count));
        param_count += 1;
    }

    if category_data.description.is_some() {
        params.push(format!("description = ${}", param_count));
        param_count += 1;
    }

    if !params.is_empty() {
        query.push_str(", ");
        query.push_str(&params.join(", "));
    }

    query.push_str(&format!(
        " WHERE id = ${} RETURNING id, name, slug, description, created_at, updated_at",
        param_count
    ));

    let mut sql_query = sqlx::query_as::<_, Category>(&query);

    if let Some(name) = &category_data.name {
        sql_query = sql_query.bind(name);
    }

    if let Some(slug) = &category_data.slug {
        sql_query = sql_query.bind(slug);
    }

    if let Some(description) = &category_data.description {
        sql_query = sql_query.bind(description);
    }

    sql_query = sql_query.bind(category_id);

    let result = sql_query.fetch_one(pool.get_ref()).await;

    match result {
        Ok(category) => HttpResponse::Ok().json(category),
        Err(e) => {
            log::error!("Failed to update category: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update category"
            }))
        }
    }
}

pub async fn delete_category(
    pool: web::Data<PgPool>,
    category_id: web::Path<Uuid>,
) -> impl Responder {
    let result = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(category_id.into_inner())
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::NoContent().finish(),
        Ok(_) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Category not found"
        })),
        Err(e) => {
            log::error!("Failed to delete category: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete category"
            }))
        }
    }
}
