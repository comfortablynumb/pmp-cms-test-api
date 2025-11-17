use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{CreateUserRequest, UpdateUserRequest, User};

pub async fn create_user(
    pool: web::Data<PgPool>,
    user_data: web::Json<CreateUserRequest>,
) -> impl Responder {
    let result = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, email)
        VALUES ($1, $2)
        RETURNING id, name, email, created_at, updated_at
        "#,
    )
    .bind(&user_data.name)
    .bind(&user_data.email)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(user) => HttpResponse::Created().json(user),
        Err(e) => {
            log::error!("Failed to create user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create user"
            }))
        }
    }
}

pub async fn list_users(pool: web::Data<PgPool>) -> impl Responder {
    let result = sqlx::query_as::<_, User>(
        r#"
        SELECT id, name, email, created_at, updated_at
        FROM users
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(e) => {
            log::error!("Failed to fetch users: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch users"
            }))
        }
    }
}

pub async fn get_user(pool: web::Data<PgPool>, user_id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query_as::<_, User>(
        r#"
        SELECT id, name, email, created_at, updated_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id.into_inner())
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => {
            log::error!("Failed to fetch user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch user"
            }))
        }
    }
}

pub async fn update_user(
    pool: web::Data<PgPool>,
    user_id: web::Path<Uuid>,
    user_data: web::Json<UpdateUserRequest>,
) -> impl Responder {
    let user_id = user_id.into_inner();

    // Check if user exists
    let exists = sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(user_id)
        .fetch_one(pool.get_ref())
        .await;

    match exists {
        Ok(false) | Err(sqlx::Error::RowNotFound) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }));
        }
        Err(e) => {
            log::error!("Failed to check user existence: {:?}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update user"
            }));
        }
        Ok(true) => {}
    }

    // Build dynamic update query
    let mut query = String::from("UPDATE users SET updated_at = NOW()");
    let mut params: Vec<String> = Vec::new();
    let mut param_count = 1;

    if let Some(name) = &user_data.name {
        params.push(format!("name = ${}", param_count));
        param_count += 1;
    }

    if let Some(email) = &user_data.email {
        params.push(format!("email = ${}", param_count));
        param_count += 1;
    }

    if !params.is_empty() {
        query.push_str(", ");
        query.push_str(&params.join(", "));
    }

    query.push_str(&format!(" WHERE id = ${} RETURNING id, name, email, created_at, updated_at", param_count));

    let mut sql_query = sqlx::query_as::<_, User>(&query);

    if let Some(name) = &user_data.name {
        sql_query = sql_query.bind(name);
    }

    if let Some(email) = &user_data.email {
        sql_query = sql_query.bind(email);
    }

    sql_query = sql_query.bind(user_id);

    let result = sql_query.fetch_one(pool.get_ref()).await;

    match result {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => {
            log::error!("Failed to update user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update user"
            }))
        }
    }
}

pub async fn delete_user(pool: web::Data<PgPool>, user_id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id.into_inner())
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::NoContent().finish(),
        Ok(_) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => {
            log::error!("Failed to delete user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete user"
            }))
        }
    }
}
