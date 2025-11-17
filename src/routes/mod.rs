use actix_web::web;
use crate::handlers::{health, user, page, category};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg
        // Health check
        .route("/_/health", web::get().to(health::health_check))
        // User routes
        .service(
            web::scope("/api/v1/user")
                .route("", web::post().to(user::create_user))
                .route("", web::get().to(user::list_users))
                .route("/{id}", web::get().to(user::get_user))
                .route("/{id}", web::put().to(user::update_user))
                .route("/{id}", web::delete().to(user::delete_user))
        )
        // Page routes
        .service(
            web::scope("/api/v1/page")
                .route("", web::post().to(page::create_page))
                .route("", web::get().to(page::list_pages))
                .route("/{id}", web::get().to(page::get_page))
                .route("/{id}", web::put().to(page::update_page))
                .route("/{id}", web::delete().to(page::delete_page))
        )
        // Category routes
        .service(
            web::scope("/api/v1/category")
                .route("", web::post().to(category::create_category))
                .route("", web::get().to(category::list_categories))
                .route("/{id}", web::get().to(category::get_category))
                .route("/{id}", web::put().to(category::update_category))
                .route("/{id}", web::delete().to(category::delete_category))
        );
}
