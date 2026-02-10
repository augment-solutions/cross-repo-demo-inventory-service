use actix_web::{web, HttpResponse, Responder};
use serde_json::json;
use tracing::{error, info};
use uuid::Uuid;
use validator::Validate;

use crate::models::*;
use crate::services::InventoryService;

pub struct AppState {
    pub inventory_service: InventoryService,
}

// Health check endpoint
pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(json!({
        "service": "inventory-service",
        "version": "1.0.0",
        "status": "healthy"
    }))
}

// Reserve stock endpoint
pub async fn reserve_stock(
    state: web::Data<AppState>,
    request: web::Json<ReserveStockRequest>,
) -> impl Responder {
    info!("POST /api/v1/inventory/reserve - order_id: {}", request.order_id);

    if let Err(e) = request.validate() {
        error!("Validation error: {:?}", e);
        return HttpResponse::BadRequest().json(json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    match state.inventory_service.reserve_stock(request.into_inner()).await {
        Ok(response) => {
            info!("Stock reserved successfully for order: {}", response.order_id);
            HttpResponse::Created().json(response)
        }
        Err(e) => {
            error!("Failed to reserve stock: {}", e);
            HttpResponse::BadRequest().json(json!({
                "error": "Failed to reserve stock",
                "message": e.to_string()
            }))
        }
    }
}

// Release stock endpoint
pub async fn release_stock(
    state: web::Data<AppState>,
    request: web::Json<ReleaseStockRequest>,
) -> impl Responder {
    info!("POST /api/v1/inventory/release - order_id: {}", request.order_id);

    match state.inventory_service.release_stock(request.into_inner()).await {
        Ok(response) => {
            info!("Stock released successfully for order: {}", response.order_id);
            HttpResponse::Ok().json(response)
        }
        Err(e) => {
            error!("Failed to release stock: {}", e);
            HttpResponse::BadRequest().json(json!({
                "error": "Failed to release stock",
                "message": e.to_string()
            }))
        }
    }
}

// Get product endpoint
pub async fn get_product(
    state: web::Data<AppState>,
    product_id: web::Path<Uuid>,
) -> impl Responder {
    info!("GET /api/v1/products/{}", product_id);

    match state.inventory_service.get_product(*product_id) {
        Ok(product) => HttpResponse::Ok().json(product),
        Err(e) => {
            error!("Failed to get product: {}", e);
            HttpResponse::NotFound().json(json!({
                "error": "Product not found",
                "message": e.to_string()
            }))
        }
    }
}

// List products endpoint
pub async fn list_products(
    state: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let limit = query
        .get("limit")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(10);
    let offset = query
        .get("offset")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);

    info!("GET /api/v1/products - limit: {}, offset: {}", limit, offset);

    match state.inventory_service.list_products(limit, offset) {
        Ok(products) => HttpResponse::Ok().json(products),
        Err(e) => {
            error!("Failed to list products: {}", e);
            HttpResponse::InternalServerError().json(json!({
                "error": "Failed to list products",
                "message": e.to_string()
            }))
        }
    }
}

// Get inventory endpoint
pub async fn get_inventory(
    state: web::Data<AppState>,
    product_id: web::Path<Uuid>,
) -> impl Responder {
    info!("GET /api/v1/inventory/{}", product_id);

    match state.inventory_service.get_inventory(*product_id) {
        Ok(inventory) => HttpResponse::Ok().json(inventory),
        Err(e) => {
            error!("Failed to get inventory: {}", e);
            HttpResponse::NotFound().json(json!({
                "error": "Inventory not found",
                "message": e.to_string()
            }))
        }
    }
}

// Update inventory endpoint
pub async fn update_inventory(
    state: web::Data<AppState>,
    product_id: web::Path<Uuid>,
    request: web::Json<UpdateInventoryRequest>,
) -> impl Responder {
    info!("PUT /api/v1/inventory/{}", product_id);

    if let Err(e) = request.validate() {
        error!("Validation error: {:?}", e);
        return HttpResponse::BadRequest().json(json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    match state.inventory_service.update_inventory(*product_id, request.into_inner()) {
        Ok(inventory) => HttpResponse::Ok().json(inventory),
        Err(e) => {
            error!("Failed to update inventory: {}", e);
            HttpResponse::BadRequest().json(json!({
                "error": "Failed to update inventory",
                "message": e.to_string()
            }))
        }
    }
}

