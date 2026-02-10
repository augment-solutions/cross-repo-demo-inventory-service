#[cfg(test)]
mod tests {
    use uuid::Uuid;

    #[test]
    fn test_reservation_item_validation() {
        use inventory_service::models::ReservationItem;

        let item = ReservationItem {
            product_id: Uuid::new_v4(),
            quantity: 5,
        };

        assert_eq!(item.quantity, 5);
    }

    #[test]
    fn test_reserve_stock_request_validation() {
        use inventory_service::models::{ReservationItem, ReserveStockRequest};
        use validator::Validate;

        let request = ReserveStockRequest {
            order_id: Uuid::new_v4(),
            items: vec![ReservationItem {
                product_id: Uuid::new_v4(),
                quantity: 5,
            }],
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_reserve_stock_request_empty_items() {
        use inventory_service::models::ReserveStockRequest;
        use validator::Validate;

        let request = ReserveStockRequest {
            order_id: Uuid::new_v4(),
            items: vec![],
        };

        assert!(request.validate().is_err());
    }

    #[test]
    fn test_reservation_item_invalid_quantity() {
        use inventory_service::models::ReservationItem;
        use validator::Validate;

        let item = ReservationItem {
            product_id: Uuid::new_v4(),
            quantity: 0,
        };

        assert!(item.validate().is_err());
    }

    #[test]
    fn test_update_inventory_request_validation() {
        use inventory_service::models::UpdateInventoryRequest;
        use validator::Validate;

        let request = UpdateInventoryRequest { quantity: 100 };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_update_inventory_request_negative_quantity() {
        use inventory_service::models::UpdateInventoryRequest;
        use validator::Validate;

        let request = UpdateInventoryRequest { quantity: -1 };

        assert!(request.validate().is_err());
    }
}

