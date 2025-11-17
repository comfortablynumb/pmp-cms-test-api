use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;

#[derive(serde::Serialize)]
struct HealthResponse {
    status: String,
    database: String,
}

pub async fn health_check(pool: web::Data<PgPool>) -> impl Responder {
    // Check database connectivity
    let db_status = match sqlx::query("SELECT 1").fetch_one(pool.get_ref()).await {
        Ok(_) => "healthy",
        Err(e) => {
            log::error!("Database health check failed: {:?}", e);
            "unhealthy"
        }
    };

    let response = HealthResponse {
        status: if db_status == "healthy" {
            "ok".to_string()
        } else {
            "degraded".to_string()
        },
        database: db_status.to_string(),
    };

    if db_status == "healthy" {
        HttpResponse::Ok().json(response)
    } else {
        HttpResponse::ServiceUnavailable().json(response)
    }
}
