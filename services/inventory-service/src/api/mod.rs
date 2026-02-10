pub mod handlers;

use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .route("/inventory/reserve", web::post().to(handlers::reserve_stock))
            .route("/inventory/release", web::post().to(handlers::release_stock))
            .route("/inventory/{product_id}", web::get().to(handlers::get_inventory))
            .route("/inventory/{product_id}", web::put().to(handlers::update_inventory))
            .route("/products", web::get().to(handlers::list_products))
            .route("/products/{product_id}", web::get().to(handlers::get_product)),
    )
    .route("/health", web::get().to(handlers::health_check))
    .route("/health", web::head().to(handlers::health_check));
}

