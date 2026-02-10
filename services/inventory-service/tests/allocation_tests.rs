#[cfg(test)]
mod allocation_tests {
    use uuid::Uuid;
    use std::collections::HashMap;

    #[derive(Debug, Clone)]
    pub struct AllocationRequest {
        pub order_id: Uuid,
        pub items: Vec<AllocationItem>,
    }

    #[derive(Debug, Clone)]
    pub struct AllocationItem {
        pub product_id: Uuid,
        pub quantity: i32,
    }

    #[derive(Debug, Clone)]
    pub struct Allocation {
        pub id: Uuid,
        pub order_id: Uuid,
        pub warehouse_id: Uuid,
        pub items: Vec<AllocatedItem>,
    }

    #[derive(Debug, Clone)]
    pub struct AllocatedItem {
        pub product_id: Uuid,
        pub quantity: i32,
        pub location: String,
    }

    pub struct AllocationService {
        stock: HashMap<Uuid, i32>, // product_id -> available quantity
    }

    impl AllocationService {
        pub fn new() -> Self {
            Self {
                stock: HashMap::new(),
            }
        }

        pub fn set_stock(&mut self, product_id: Uuid, quantity: i32) {
            self.stock.insert(product_id, quantity);
        }

        pub fn allocate(&mut self, request: AllocationRequest) -> Result<Allocation, String> {
            // Check all items can be allocated
            for item in &request.items {
                let available = self.stock.get(&item.product_id).copied().unwrap_or(0);
                if available < item.quantity {
                    return Err(format!(
                        "Insufficient stock for product {:?}",
                        item.product_id
                    ));
                }
            }

            // Perform allocation
            let mut allocated_items = Vec::new();
            for item in &request.items {
                if let Some(stock) = self.stock.get_mut(&item.product_id) {
                    *stock -= item.quantity;
                }
                allocated_items.push(AllocatedItem {
                    product_id: item.product_id,
                    quantity: item.quantity,
                    location: "WAREHOUSE-A-ZONE-1".to_string(),
                });
            }

            Ok(Allocation {
                id: Uuid::new_v4(),
                order_id: request.order_id,
                warehouse_id: Uuid::new_v4(),
                items: allocated_items,
            })
        }

        pub fn deallocate(&mut self, allocation: &Allocation) -> Result<(), String> {
            for item in &allocation.items {
                let stock = self.stock.entry(item.product_id).or_insert(0);
                *stock += item.quantity;
            }
            Ok(())
        }
    }

    #[test]
    fn test_allocate_single_item() {
        let mut service = AllocationService::new();
        let product_id = Uuid::new_v4();
        service.set_stock(product_id, 100);

        let request = AllocationRequest {
            order_id: Uuid::new_v4(),
            items: vec![AllocationItem {
                product_id,
                quantity: 10,
            }],
        };

        let result = service.allocate(request);
        assert!(result.is_ok());

        let allocation = result.unwrap();
        assert_eq!(allocation.items.len(), 1);
        assert_eq!(allocation.items[0].quantity, 10);
    }

    #[test]
    fn test_allocate_multiple_items() {
        let mut service = AllocationService::new();
        let product1 = Uuid::new_v4();
        let product2 = Uuid::new_v4();
        service.set_stock(product1, 100);
        service.set_stock(product2, 50);

        let request = AllocationRequest {
            order_id: Uuid::new_v4(),
            items: vec![
                AllocationItem {
                    product_id: product1,
                    quantity: 10,
                },
                AllocationItem {
                    product_id: product2,
                    quantity: 5,
                },
            ],
        };

        let result = service.allocate(request);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().items.len(), 2);
    }

    #[test]
    fn test_allocate_insufficient_stock() {
        let mut service = AllocationService::new();
        let product_id = Uuid::new_v4();
        service.set_stock(product_id, 5);

        let request = AllocationRequest {
            order_id: Uuid::new_v4(),
            items: vec![AllocationItem {
                product_id,
                quantity: 10,
            }],
        };

        let result = service.allocate(request);
        assert!(result.is_err());
    }

    #[test]
    fn test_deallocate() {
        let mut service = AllocationService::new();
        let product_id = Uuid::new_v4();
        service.set_stock(product_id, 100);

        let request = AllocationRequest {
            order_id: Uuid::new_v4(),
            items: vec![AllocationItem {
                product_id,
                quantity: 30,
            }],
        };

        let allocation = service.allocate(request).unwrap();
        assert_eq!(*service.stock.get(&product_id).unwrap(), 70);

        service.deallocate(&allocation).unwrap();
        assert_eq!(*service.stock.get(&product_id).unwrap(), 100);
    }

    #[test]
    fn test_allocation_location_assignment() {
        let mut service = AllocationService::new();
        let product_id = Uuid::new_v4();
        service.set_stock(product_id, 100);

        let request = AllocationRequest {
            order_id: Uuid::new_v4(),
            items: vec![AllocationItem {
                product_id,
                quantity: 10,
            }],
        };

        let allocation = service.allocate(request).unwrap();
        assert!(!allocation.items[0].location.is_empty());
    }
}

