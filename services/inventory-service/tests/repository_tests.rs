#[cfg(test)]
mod repository_tests {
    use uuid::Uuid;
    use std::collections::HashMap;

    #[derive(Debug, Clone)]
    pub struct InventoryItem {
        pub id: Uuid,
        pub product_id: Uuid,
        pub warehouse_id: Uuid,
        pub quantity: i32,
        pub sku: String,
    }

    pub struct MockInventoryRepository {
        items: HashMap<Uuid, InventoryItem>,
    }

    impl MockInventoryRepository {
        pub fn new() -> Self {
            Self {
                items: HashMap::new(),
            }
        }

        pub fn save(&mut self, item: InventoryItem) -> Result<InventoryItem, String> {
            self.items.insert(item.id, item.clone());
            Ok(item)
        }

        pub fn find_by_id(&self, id: Uuid) -> Option<&InventoryItem> {
            self.items.get(&id)
        }

        pub fn find_by_product_id(&self, product_id: Uuid) -> Vec<&InventoryItem> {
            self.items
                .values()
                .filter(|item| item.product_id == product_id)
                .collect()
        }

        pub fn find_by_warehouse(&self, warehouse_id: Uuid) -> Vec<&InventoryItem> {
            self.items
                .values()
                .filter(|item| item.warehouse_id == warehouse_id)
                .collect()
        }

        pub fn find_by_sku(&self, sku: &str) -> Option<&InventoryItem> {
            self.items.values().find(|item| item.sku == sku)
        }

        pub fn update(&mut self, item: InventoryItem) -> Result<InventoryItem, String> {
            if !self.items.contains_key(&item.id) {
                return Err("Item not found".to_string());
            }
            self.items.insert(item.id, item.clone());
            Ok(item)
        }

        pub fn delete(&mut self, id: Uuid) -> Result<(), String> {
            if self.items.remove(&id).is_none() {
                return Err("Item not found".to_string());
            }
            Ok(())
        }

        pub fn count(&self) -> usize {
            self.items.len()
        }
    }

    #[test]
    fn test_save_inventory_item() {
        let mut repo = MockInventoryRepository::new();
        let item = InventoryItem {
            id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            quantity: 100,
            sku: "SKU-001".to_string(),
        };

        let result = repo.save(item.clone());
        assert!(result.is_ok());
        assert_eq!(repo.count(), 1);
    }

    #[test]
    fn test_find_by_id() {
        let mut repo = MockInventoryRepository::new();
        let id = Uuid::new_v4();
        let item = InventoryItem {
            id,
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            quantity: 50,
            sku: "SKU-002".to_string(),
        };
        repo.save(item).unwrap();

        let found = repo.find_by_id(id);
        assert!(found.is_some());
        assert_eq!(found.unwrap().quantity, 50);
    }

    #[test]
    fn test_find_by_id_not_found() {
        let repo = MockInventoryRepository::new();
        let found = repo.find_by_id(Uuid::new_v4());
        assert!(found.is_none());
    }

    #[test]
    fn test_find_by_product_id() {
        let mut repo = MockInventoryRepository::new();
        let product_id = Uuid::new_v4();

        for i in 0..3 {
            repo.save(InventoryItem {
                id: Uuid::new_v4(),
                product_id,
                warehouse_id: Uuid::new_v4(),
                quantity: 10 * (i + 1),
                sku: format!("SKU-{}", i),
            }).unwrap();
        }

        let items = repo.find_by_product_id(product_id);
        assert_eq!(items.len(), 3);
    }

    #[test]
    fn test_find_by_warehouse() {
        let mut repo = MockInventoryRepository::new();
        let warehouse_id = Uuid::new_v4();

        for i in 0..2 {
            repo.save(InventoryItem {
                id: Uuid::new_v4(),
                product_id: Uuid::new_v4(),
                warehouse_id,
                quantity: 25,
                sku: format!("WH-SKU-{}", i),
            }).unwrap();
        }

        let items = repo.find_by_warehouse(warehouse_id);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn test_find_by_sku() {
        let mut repo = MockInventoryRepository::new();
        repo.save(InventoryItem {
            id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            quantity: 75,
            sku: "UNIQUE-SKU".to_string(),
        }).unwrap();

        let found = repo.find_by_sku("UNIQUE-SKU");
        assert!(found.is_some());
        assert_eq!(found.unwrap().quantity, 75);
    }

    #[test]
    fn test_update_item() {
        let mut repo = MockInventoryRepository::new();
        let id = Uuid::new_v4();
        let mut item = InventoryItem {
            id,
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            quantity: 100,
            sku: "UPDATE-SKU".to_string(),
        };
        repo.save(item.clone()).unwrap();

        item.quantity = 50;
        let result = repo.update(item);
        assert!(result.is_ok());
        assert_eq!(repo.find_by_id(id).unwrap().quantity, 50);
    }

    #[test]
    fn test_delete_item() {
        let mut repo = MockInventoryRepository::new();
        let id = Uuid::new_v4();
        repo.save(InventoryItem {
            id,
            product_id: Uuid::new_v4(),
            warehouse_id: Uuid::new_v4(),
            quantity: 100,
            sku: "DELETE-SKU".to_string(),
        }).unwrap();

        let result = repo.delete(id);
        assert!(result.is_ok());
        assert_eq!(repo.count(), 0);
    }
}

