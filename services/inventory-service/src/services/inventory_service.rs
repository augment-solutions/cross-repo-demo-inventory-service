use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use diesel::prelude::*;
use tracing::{info, warn, error};
use uuid::Uuid;

use crate::db::schema::{inventory, products, reservations};
use crate::db::DbPool;
use crate::models::*;
use crate::services::event_publisher::EventPublisher;

pub struct InventoryService {
    pool: DbPool,
    event_publisher: EventPublisher,
    low_stock_threshold: i32,
    reservation_ttl_seconds: i64,
}

impl InventoryService {
    pub fn new(
        pool: DbPool,
        event_publisher: EventPublisher,
        low_stock_threshold: i32,
        reservation_ttl_seconds: i64,
    ) -> Self {
        Self {
            pool,
            event_publisher,
            low_stock_threshold,
            reservation_ttl_seconds,
        }
    }

    pub async fn reserve_stock(&self, request: ReserveStockRequest) -> Result<ReserveStockResponse> {
        let mut conn = self.pool.get()?;

        info!("Reserving stock for order: {}", request.order_id);

        // Start transaction
        let result = conn.transaction::<_, anyhow::Error, _>(|conn| {
            let mut reserved_items = Vec::new();

            for item in &request.items {
                // Get inventory with pessimistic lock (FOR UPDATE)
                let inv = inventory::table
                    .filter(inventory::product_id.eq(item.product_id))
                    .for_update()
                    .first::<Inventory>(conn)
                    .map_err(|_| anyhow!("Product not found: {}", item.product_id))?;

                // Check if enough stock is available
                let available = inv.quantity - inv.reserved_quantity;
                if available < item.quantity {
                    return Err(anyhow!(
                        "Insufficient stock for product {}: available={}, requested={}",
                        item.product_id,
                        available,
                        item.quantity
                    ));
                }

                // Update reserved quantity
                diesel::update(inventory::table.find(inv.id))
                    .set(inventory::reserved_quantity.eq(inv.reserved_quantity + item.quantity))
                    .execute(conn)?;

                reserved_items.push(item.clone());

                info!(
                    "Reserved {} units of product {} for order {}",
                    item.quantity, item.product_id, request.order_id
                );
            }

            // Create reservation record
            let expires_at = Utc::now().naive_utc() + Duration::seconds(self.reservation_ttl_seconds);
            let new_reservation = NewReservation {
                order_id: request.order_id,
                product_id: request.items[0].product_id, // Store first item's product_id
                quantity: request.items.iter().map(|i| i.quantity).sum(),
                status: "active".to_string(),
                expires_at,
            };

            let reservation = diesel::insert_into(reservations::table)
                .values(&new_reservation)
                .get_result::<Reservation>(conn)?;

            Ok((reservation, reserved_items, expires_at))
        })?;

        let (reservation, reserved_items, expires_at) = result;

        // Publish inventory.reserved event (outside transaction)
        self.event_publisher.publish_inventory_reserved(
            reservation.id,
            request.order_id,
            &reserved_items,
        ).await?;

        // Check for low stock and publish alert if needed (outside transaction)
        for item in &request.items {
            let mut conn = self.pool.get()?;
            let inv = inventory::table
                .filter(inventory::product_id.eq(item.product_id))
                .first::<Inventory>(&mut conn)?;

            let available = inv.quantity - inv.reserved_quantity;
            if available < self.low_stock_threshold {
                warn!(
                    "Low stock alert for product {}: available={}",
                    item.product_id, available
                );
                self.event_publisher.publish_low_stock_alert(item.product_id, available).await?;
            }
        }

        Ok(ReserveStockResponse {
            reservation_id: reservation.id,
            order_id: request.order_id,
            items: reserved_items,
            status: "reserved".to_string(),
            expires_at: expires_at.to_string(),
        })
    }

    pub async fn release_stock(&self, request: ReleaseStockRequest) -> Result<ReleaseStockResponse> {
        let mut conn = self.pool.get()?;

        info!("Releasing stock for order: {}", request.order_id);

        conn.transaction::<_, anyhow::Error, _>(|conn| {
            // Find active reservations for this order
            let order_reservations = reservations::table
                .filter(reservations::order_id.eq(request.order_id))
                .filter(reservations::status.eq("active"))
                .load::<Reservation>(conn)?;

            if order_reservations.is_empty() {
                return Err(anyhow!("No active reservations found for order {}", request.order_id));
            }

            for reservation in &order_reservations {
                // Get inventory
                let inv = inventory::table
                    .filter(inventory::product_id.eq(reservation.product_id))
                    .for_update()
                    .first::<Inventory>(conn)?;

                // Release reserved quantity
                let new_reserved = (inv.reserved_quantity - reservation.quantity).max(0);
                diesel::update(inventory::table.find(inv.id))
                    .set(inventory::reserved_quantity.eq(new_reserved))
                    .execute(conn)?;

                info!(
                    "Released {} units of product {} for order {}",
                    reservation.quantity, reservation.product_id, request.order_id
                );
            }

            // Mark reservations as released
            diesel::update(
                reservations::table
                    .filter(reservations::order_id.eq(request.order_id))
                    .filter(reservations::status.eq("active"))
            )
            .set(reservations::status.eq("released"))
            .execute(conn)?;

            Ok(())
        })?;

        // Publish inventory.released event (outside transaction)
        self.event_publisher.publish_inventory_released(request.order_id).await?;

        Ok(ReleaseStockResponse {
            order_id: request.order_id,
            status: "released".to_string(),
            message: "Stock released successfully".to_string(),
        })
    }

    pub fn get_product(&self, product_id: Uuid) -> Result<ProductResponse> {
        let mut conn = self.pool.get()?;

        let product = products::table
            .find(product_id)
            .first::<Product>(&mut conn)
            .map_err(|_| anyhow!("Product not found: {}", product_id))?;

        let inv = inventory::table
            .filter(inventory::product_id.eq(product_id))
            .first::<Inventory>(&mut conn)
            .map_err(|_| anyhow!("Inventory not found for product: {}", product_id))?;

        Ok(product.to_response(&inv))
    }

    pub fn list_products(&self, limit: i64, offset: i64) -> Result<Vec<ProductResponse>> {
        let mut conn = self.pool.get()?;

        let products_list = products::table
            .limit(limit)
            .offset(offset)
            .load::<Product>(&mut conn)?;

        let mut responses = Vec::new();
        for product in products_list {
            if let Ok(inv) = inventory::table
                .filter(inventory::product_id.eq(product.id))
                .first::<Inventory>(&mut conn)
            {
                responses.push(product.to_response(&inv));
            }
        }

        Ok(responses)
    }

    pub fn get_inventory(&self, product_id: Uuid) -> Result<Inventory> {
        let mut conn = self.pool.get()?;

        inventory::table
            .filter(inventory::product_id.eq(product_id))
            .first::<Inventory>(&mut conn)
            .map_err(|_| anyhow!("Inventory not found for product: {}", product_id))
    }

    pub fn update_inventory(&self, product_id: Uuid, request: UpdateInventoryRequest) -> Result<Inventory> {
        let mut conn = self.pool.get()?;

        let inv = inventory::table
            .filter(inventory::product_id.eq(product_id))
            .first::<Inventory>(&mut conn)
            .map_err(|_| anyhow!("Inventory not found for product: {}", product_id))?;

        let updated = diesel::update(inventory::table.find(inv.id))
            .set(inventory::quantity.eq(request.quantity))
            .get_result::<Inventory>(&mut conn)?;

        info!("Updated inventory for product {}: quantity={}", product_id, request.quantity);

        Ok(updated)
    }

    pub fn deduct_stock(&self, product_id: Uuid, quantity: i32) -> Result<()> {
        let mut conn = self.pool.get()?;

        conn.transaction::<_, anyhow::Error, _>(|conn| {
            let inv = inventory::table
                .filter(inventory::product_id.eq(product_id))
                .for_update()
                .first::<Inventory>(conn)?;

            // Deduct from both quantity and reserved_quantity
            let new_quantity = (inv.quantity - quantity).max(0);
            let new_reserved = (inv.reserved_quantity - quantity).max(0);

            diesel::update(inventory::table.find(inv.id))
                .set((
                    inventory::quantity.eq(new_quantity),
                    inventory::reserved_quantity.eq(new_reserved),
                ))
                .execute(conn)?;

            info!("Deducted {} units from product {}", quantity, product_id);

            Ok(())
        })
    }
}

