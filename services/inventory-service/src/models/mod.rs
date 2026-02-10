use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::db::schema::{inventory, products, reservations};

// Product entity
#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = products)]
pub struct Product {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub price: bigdecimal::BigDecimal,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = products)]
pub struct NewProduct {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub price: bigdecimal::BigDecimal,
}

// Inventory entity
#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = inventory)]
pub struct Inventory {
    pub id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: i32,
    pub reserved_quantity: i32,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = inventory)]
pub struct NewInventory {
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: i32,
    pub reserved_quantity: i32,
}

// Reservation entity
#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = reservations)]
pub struct Reservation {
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub expires_at: NaiveDateTime,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = reservations)]
pub struct NewReservation {
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub status: String,
    pub expires_at: NaiveDateTime,
}

// DTOs
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct ReserveStockRequest {
    pub order_id: Uuid,
    #[validate(length(min = 1))]
    pub items: Vec<ReservationItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ReservationItem {
    pub product_id: Uuid,
    #[validate(range(min = 1))]
    pub quantity: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReserveStockResponse {
    pub reservation_id: Uuid,
    pub order_id: Uuid,
    pub items: Vec<ReservationItem>,
    pub status: String,
    pub expires_at: String,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct ReleaseStockRequest {
    pub order_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReleaseStockResponse {
    pub order_id: Uuid,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProductResponse {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub price: String,
    pub available_quantity: i32,
    pub reserved_quantity: i32,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateProductRequest {
    #[validate(length(min = 1))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub price: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateInventoryRequest {
    #[validate(range(min = 0))]
    pub quantity: i32,
}

impl Product {
    pub fn to_response(&self, inventory: &Inventory) -> ProductResponse {
        ProductResponse {
            id: self.id,
            sku: self.sku.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            price: self.price.to_string(),
            available_quantity: inventory.quantity - inventory.reserved_quantity,
            reserved_quantity: inventory.reserved_quantity,
        }
    }
}

