use anyhow::Result;
use event_driven_common::{EventPublisher as CommonEventPublisher, RedisStreamsClient};
use serde_json::json;
use uuid::Uuid;

use crate::models::ReservationItem;

pub struct EventPublisher {
    redis_client: RedisStreamsClient,
    envelope_publisher: CommonEventPublisher,
}

impl EventPublisher {
    pub fn new(redis_url: &str, service_name: &str) -> Result<Self> {
        let redis_client = RedisStreamsClient::new(redis_url)?;
        let envelope_publisher = CommonEventPublisher::new(service_name.to_string());
        Ok(Self {
            redis_client,
            envelope_publisher,
        })
    }

    pub async fn publish_inventory_reserved(
        &self,
        reservation_id: Uuid,
        order_id: Uuid,
        items: &[ReservationItem],
    ) -> Result<()> {
        let data = json!({
            "reservation_id": reservation_id.to_string(),
            "order_id": order_id.to_string(),
            "items": items.iter().map(|item| json!({
                "product_id": item.product_id.to_string(),
                "quantity": item.quantity,
            })).collect::<Vec<_>>(),
        });

        let envelope = self.envelope_publisher.create_envelope("inventory.reserved".to_string(), data);
        let payload = serde_json::to_string(&envelope)?;
        self.redis_client.publish("inventory.reserved", &payload).await?;
        Ok(())
    }

    pub async fn publish_inventory_released(&self, order_id: Uuid) -> Result<()> {
        let data = json!({
            "order_id": order_id.to_string(),
        });

        let envelope = self.envelope_publisher.create_envelope("inventory.released".to_string(), data);
        let payload = serde_json::to_string(&envelope)?;
        self.redis_client.publish("inventory.released", &payload).await?;
        Ok(())
    }

    pub async fn publish_low_stock_alert(&self, product_id: Uuid, available_quantity: i32) -> Result<()> {
        let data = json!({
            "product_id": product_id.to_string(),
            "available_quantity": available_quantity,
        });

        let envelope = self.envelope_publisher.create_envelope("inventory.low_stock".to_string(), data);
        let payload = serde_json::to_string(&envelope)?;
        self.redis_client.publish("inventory.low_stock", &payload).await?;
        Ok(())
    }
}

