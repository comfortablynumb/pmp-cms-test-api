use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{CreatePageRequest, Page, UpdatePageRequest};

pub async fn create_page(
    pool: web::Data<PgPool>,
    page_data: web::Json<CreatePageRequest>,
) -> impl Responder {
    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            log::error!("Failed to start transaction: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create page"
            }));
        }
    };

    let result = sqlx::query_as::<_, Page>(
        r#"
        INSERT INTO pages (title, slug, content, published)
        VALUES ($1, $2, $3, $4)
        RETURNING id, title, slug, content, published, created_at, updated_at
        "#,
    )
    .bind(&page_data.title)
    .bind(&page_data.slug)
    .bind(&page_data.content)
    .bind(page_data.published.unwrap_or(false))
    .fetch_one(&mut *tx)
    .await;

    let page = match result {
        Ok(page) => page,
        Err(e) => {
            log::error!("Failed to create page: {:?}", e);
            let _ = tx.rollback().await;
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create page"
            }));
        }
    };

    // Associate categories if provided
    if let Some(category_ids) = &page_data.category_ids {
        for category_id in category_ids {
            let result = sqlx::query(
                "INSERT INTO page_categories (page_id, category_id) VALUES ($1, $2)",
            )
            .bind(page.id)
            .bind(category_id)
            .execute(&mut *tx)
            .await;

            if let Err(e) = result {
                log::error!("Failed to associate category: {:?}", e);
                let _ = tx.rollback().await;
                return HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to associate categories"
                }));
            }
        }
    }

    if let Err(e) = tx.commit().await {
        log::error!("Failed to commit transaction: {:?}", e);
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to create page"
        }));
    }

    HttpResponse::Created().json(page)
}

pub async fn list_pages(pool: web::Data<PgPool>) -> impl Responder {
    let result = sqlx::query_as::<_, Page>(
        r#"
        SELECT id, title, slug, content, published, created_at, updated_at
        FROM pages
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(pages) => HttpResponse::Ok().json(pages),
        Err(e) => {
            log::error!("Failed to fetch pages: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch pages"
            }))
        }
    }
}

pub async fn get_page(pool: web::Data<PgPool>, page_id: web::Path<Uuid>) -> impl Responder {
    let page_id = page_id.into_inner();

    let page_result = sqlx::query_as::<_, Page>(
        r#"
        SELECT id, title, slug, content, published, created_at, updated_at
        FROM pages
        WHERE id = $1
        "#,
    )
    .bind(page_id)
    .fetch_one(pool.get_ref())
    .await;

    let page = match page_result {
        Ok(page) => page,
        Err(sqlx::Error::RowNotFound) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Page not found"
            }));
        }
        Err(e) => {
            log::error!("Failed to fetch page: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch page"
            }));
        }
    };

    // Fetch associated categories
    let categories_result = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT category_id
        FROM page_categories
        WHERE page_id = $1
        "#,
    )
    .bind(page_id)
    .fetch_all(pool.get_ref())
    .await;

    let categories = match categories_result {
        Ok(cats) => cats,
        Err(e) => {
            log::error!("Failed to fetch page categories: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch page"
            }));
        }
    };

    HttpResponse::Ok().json(serde_json::json!({
        "id": page.id,
        "title": page.title,
        "slug": page.slug,
        "content": page.content,
        "published": page.published,
        "created_at": page.created_at,
        "updated_at": page.updated_at,
        "categories": categories,
    }))
}

pub async fn update_page(
    pool: web::Data<PgPool>,
    page_id: web::Path<Uuid>,
    page_data: web::Json<UpdatePageRequest>,
) -> impl Responder {
    let page_id = page_id.into_inner();

    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            log::error!("Failed to start transaction: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update page"
            }));
        }
    };

    // Check if page exists
    let exists = sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM pages WHERE id = $1)")
        .bind(page_id)
        .fetch_one(&mut *tx)
        .await;

    match exists {
        Ok(false) | Err(sqlx::Error::RowNotFound) => {
            let _ = tx.rollback().await;
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Page not found"
            }));
        }
        Err(e) => {
            log::error!("Failed to check page existence: {:?}", e);
            let _ = tx.rollback().await;
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update page"
            }));
        }
        Ok(true) => {}
    }

    // Build dynamic update query
    let mut query = String::from("UPDATE pages SET updated_at = NOW()");
    let mut params: Vec<String> = Vec::new();
    let mut param_count = 1;

    if let Some(title) = &page_data.title {
        params.push(format!("title = ${}", param_count));
        param_count += 1;
    }

    if let Some(slug) = &page_data.slug {
        params.push(format!("slug = ${}", param_count));
        param_count += 1;
    }

    if let Some(content) = &page_data.content {
        params.push(format!("content = ${}", param_count));
        param_count += 1;
    }

    if let Some(published) = &page_data.published {
        params.push(format!("published = ${}", param_count));
        param_count += 1;
    }

    if !params.is_empty() {
        query.push_str(", ");
        query.push_str(&params.join(", "));
    }

    query.push_str(&format!(
        " WHERE id = ${} RETURNING id, title, slug, content, published, created_at, updated_at",
        param_count
    ));

    let mut sql_query = sqlx::query_as::<_, Page>(&query);

    if let Some(title) = &page_data.title {
        sql_query = sql_query.bind(title);
    }

    if let Some(slug) = &page_data.slug {
        sql_query = sql_query.bind(slug);
    }

    if let Some(content) = &page_data.content {
        sql_query = sql_query.bind(content);
    }

    if let Some(published) = &page_data.published {
        sql_query = sql_query.bind(published);
    }

    sql_query = sql_query.bind(page_id);

    let page = match sql_query.fetch_one(&mut *tx).await {
        Ok(page) => page,
        Err(e) => {
            log::error!("Failed to update page: {:?}", e);
            let _ = tx.rollback().await;
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update page"
            }));
        }
    };

    // Update categories if provided
    if let Some(category_ids) = &page_data.category_ids {
        // Delete existing associations
        if let Err(e) = sqlx::query("DELETE FROM page_categories WHERE page_id = $1")
            .bind(page_id)
            .execute(&mut *tx)
            .await
        {
            log::error!("Failed to delete page categories: {:?}", e);
            let _ = tx.rollback().await;
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update page categories"
            }));
        }

        // Insert new associations
        for category_id in category_ids {
            if let Err(e) = sqlx::query(
                "INSERT INTO page_categories (page_id, category_id) VALUES ($1, $2)",
            )
            .bind(page_id)
            .bind(category_id)
            .execute(&mut *tx)
            .await
            {
                log::error!("Failed to associate category: {:?}", e);
                let _ = tx.rollback().await;
                return HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to update page categories"
                }));
            }
        }
    }

    if let Err(e) = tx.commit().await {
        log::error!("Failed to commit transaction: {:?}", e);
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to update page"
        }));
    }

    HttpResponse::Ok().json(page)
}

pub async fn delete_page(pool: web::Data<PgPool>, page_id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query("DELETE FROM pages WHERE id = $1")
        .bind(page_id.into_inner())
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::NoContent().finish(),
        Ok(_) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Page not found"
        })),
        Err(e) => {
            log::error!("Failed to delete page: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete page"
            }))
        }
    }
}
