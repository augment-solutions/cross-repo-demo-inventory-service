#[cfg(test)]
mod stock_level_tests {
    use uuid::Uuid;

    #[derive(Debug, Clone)]
    pub struct StockLevel {
        pub product_id: Uuid,
        pub warehouse_id: Uuid,
        pub available: i32,
        pub reserved: i32,
        pub incoming: i32,
    }

    impl StockLevel {
        pub fn new(product_id: Uuid, warehouse_id: Uuid, available: i32) -> Self {
            Self {
                product_id,
                warehouse_id,
                available,
                reserved: 0,
                incoming: 0,
            }
        }

        pub fn total_available(&self) -> i32 {
            self.available - self.reserved
        }

        pub fn can_fulfill(&self, quantity: i32) -> bool {
            self.total_available() >= quantity
        }

        pub fn reserve(&mut self, quantity: i32) -> Result<(), String> {
            if !self.can_fulfill(quantity) {
                return Err("Insufficient stock".to_string());
            }
            self.reserved += quantity;
            Ok(())
        }

        pub fn release(&mut self, quantity: i32) -> Result<(), String> {
            if self.reserved < quantity {
                return Err("Cannot release more than reserved".to_string());
            }
            self.reserved -= quantity;
            Ok(())
        }

        pub fn deduct(&mut self, quantity: i32) -> Result<(), String> {
            if self.available < quantity {
                return Err("Cannot deduct more than available".to_string());
            }
            self.available -= quantity;
            if self.reserved >= quantity {
                self.reserved -= quantity;
            }
            Ok(())
        }

        pub fn add_incoming(&mut self, quantity: i32) {
            self.incoming += quantity;
        }

        pub fn receive_incoming(&mut self, quantity: i32) -> Result<(), String> {
            if self.incoming < quantity {
                return Err("Cannot receive more than incoming".to_string());
            }
            self.incoming -= quantity;
            self.available += quantity;
            Ok(())
        }
    }

    #[test]
    fn test_stock_level_creation() {
        let product_id = Uuid::new_v4();
        let warehouse_id = Uuid::new_v4();
        let stock = StockLevel::new(product_id, warehouse_id, 100);

        assert_eq!(stock.available, 100);
        assert_eq!(stock.reserved, 0);
        assert_eq!(stock.total_available(), 100);
    }

    #[test]
    fn test_can_fulfill_order() {
        let stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);

        assert!(stock.can_fulfill(50));
        assert!(stock.can_fulfill(100));
        assert!(!stock.can_fulfill(101));
    }

    #[test]
    fn test_reserve_stock() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);

        let result = stock.reserve(30);
        assert!(result.is_ok());
        assert_eq!(stock.reserved, 30);
        assert_eq!(stock.total_available(), 70);
    }

    #[test]
    fn test_reserve_insufficient_stock() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 10);

        let result = stock.reserve(20);
        assert!(result.is_err());
    }

    #[test]
    fn test_release_reservation() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);
        stock.reserve(30).unwrap();

        let result = stock.release(30);
        assert!(result.is_ok());
        assert_eq!(stock.reserved, 0);
        assert_eq!(stock.total_available(), 100);
    }

    #[test]
    fn test_release_more_than_reserved() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);
        stock.reserve(10).unwrap();

        let result = stock.release(20);
        assert!(result.is_err());
    }

    #[test]
    fn test_deduct_stock() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);

        let result = stock.deduct(30);
        assert!(result.is_ok());
        assert_eq!(stock.available, 70);
    }

    #[test]
    fn test_incoming_stock() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);

        stock.add_incoming(50);
        assert_eq!(stock.incoming, 50);

        let result = stock.receive_incoming(50);
        assert!(result.is_ok());
        assert_eq!(stock.incoming, 0);
        assert_eq!(stock.available, 150);
    }

    #[test]
    fn test_receive_more_than_incoming() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);
        stock.add_incoming(20);

        let result = stock.receive_incoming(30);
        assert!(result.is_err());
    }

    #[test]
    fn test_complex_stock_operations() {
        let mut stock = StockLevel::new(Uuid::new_v4(), Uuid::new_v4(), 100);

        // Reserve some stock
        stock.reserve(20).unwrap();
        assert_eq!(stock.total_available(), 80);

        // Add incoming
        stock.add_incoming(50);

        // Receive incoming
        stock.receive_incoming(50).unwrap();
        assert_eq!(stock.available, 150);
        assert_eq!(stock.total_available(), 130);

        // Fulfill order (deduct)
        stock.deduct(20).unwrap();
        assert_eq!(stock.available, 130);
    }
}

