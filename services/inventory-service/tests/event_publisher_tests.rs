#[cfg(test)]
mod event_publisher_tests {
    use uuid::Uuid;
    use chrono::Utc;
    use std::sync::{Arc, Mutex};

    #[derive(Debug, Clone)]
    pub enum InventoryEvent {
        StockReserved {
            order_id: Uuid,
            reservation_id: Uuid,
            items: Vec<ReservedItem>,
            timestamp: chrono::DateTime<Utc>,
        },
        StockReleased {
            order_id: Uuid,
            reservation_id: Uuid,
            timestamp: chrono::DateTime<Utc>,
        },
        StockDepleted {
            product_id: Uuid,
            warehouse_id: Uuid,
            timestamp: chrono::DateTime<Utc>,
        },
        LowStockAlert {
            product_id: Uuid,
            current_level: i32,
            threshold: i32,
            timestamp: chrono::DateTime<Utc>,
        },
        ReservationFailed {
            order_id: Uuid,
            reason: String,
            timestamp: chrono::DateTime<Utc>,
        },
    }

    #[derive(Debug, Clone)]
    pub struct ReservedItem {
        pub product_id: Uuid,
        pub quantity: i32,
    }

    pub struct MockEventPublisher {
        published_events: Arc<Mutex<Vec<InventoryEvent>>>,
    }

    impl MockEventPublisher {
        pub fn new() -> Self {
            Self {
                published_events: Arc::new(Mutex::new(Vec::new())),
            }
        }

        pub fn publish(&self, event: InventoryEvent) -> Result<(), String> {
            let mut events = self.published_events.lock().unwrap();
            events.push(event);
            Ok(())
        }

        pub fn get_published_events(&self) -> Vec<InventoryEvent> {
            self.published_events.lock().unwrap().clone()
        }

        pub fn clear(&self) {
            self.published_events.lock().unwrap().clear();
        }
    }

    #[test]
    fn test_publish_stock_reserved_event() {
        let publisher = MockEventPublisher::new();
        let order_id = Uuid::new_v4();
        let reservation_id = Uuid::new_v4();

        let event = InventoryEvent::StockReserved {
            order_id,
            reservation_id,
            items: vec![ReservedItem {
                product_id: Uuid::new_v4(),
                quantity: 5,
            }],
            timestamp: Utc::now(),
        };

        let result = publisher.publish(event);
        assert!(result.is_ok());

        let events = publisher.get_published_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_publish_stock_released_event() {
        let publisher = MockEventPublisher::new();

        let event = InventoryEvent::StockReleased {
            order_id: Uuid::new_v4(),
            reservation_id: Uuid::new_v4(),
            timestamp: Utc::now(),
        };

        let result = publisher.publish(event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_publish_low_stock_alert() {
        let publisher = MockEventPublisher::new();
        let product_id = Uuid::new_v4();

        let event = InventoryEvent::LowStockAlert {
            product_id,
            current_level: 5,
            threshold: 10,
            timestamp: Utc::now(),
        };

        let result = publisher.publish(event);
        assert!(result.is_ok());

        let events = publisher.get_published_events();
        assert_eq!(events.len(), 1);
        
        if let InventoryEvent::LowStockAlert { current_level, threshold, .. } = &events[0] {
            assert_eq!(*current_level, 5);
            assert_eq!(*threshold, 10);
        } else {
            panic!("Expected LowStockAlert event");
        }
    }

    #[test]
    fn test_publish_stock_depleted_event() {
        let publisher = MockEventPublisher::new();

        let event = InventoryEvent::StockDepleted {
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            timestamp: Utc::now(),
        };

        let result = publisher.publish(event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_publish_reservation_failed_event() {
        let publisher = MockEventPublisher::new();

        let event = InventoryEvent::ReservationFailed {
            order_id: Uuid::new_v4(),
            reason: "Insufficient stock".to_string(),
            timestamp: Utc::now(),
        };

        let result = publisher.publish(event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_multiple_events_published() {
        let publisher = MockEventPublisher::new();

        publisher.publish(InventoryEvent::StockReserved {
            order_id: Uuid::new_v4(),
            reservation_id: Uuid::new_v4(),
            items: vec![],
            timestamp: Utc::now(),
        }).unwrap();

        publisher.publish(InventoryEvent::LowStockAlert {
            product_id: Uuid::new_v4(),
            current_level: 3,
            threshold: 10,
            timestamp: Utc::now(),
        }).unwrap();

        let events = publisher.get_published_events();
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn test_clear_published_events() {
        let publisher = MockEventPublisher::new();

        publisher.publish(InventoryEvent::StockDepleted {
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            timestamp: Utc::now(),
        }).unwrap();

        assert_eq!(publisher.get_published_events().len(), 1);

        publisher.clear();
        assert_eq!(publisher.get_published_events().len(), 0);
    }
}

