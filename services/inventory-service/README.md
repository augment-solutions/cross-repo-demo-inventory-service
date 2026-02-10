# Inventory Service

Product catalog and stock management service built with Rust and Actix-web.

## Overview

The Inventory Service manages product catalog, stock levels, inventory reservations, and low stock alerts for the event-driven microservices stack. It provides synchronous REST APIs for inventory operations and publishes events to Redis Streams for asynchronous communication.

## Features

- **Product Catalog Management**: CRUD operations for products
- **Stock Tracking**: Real-time inventory level tracking
- **Inventory Reservation**: Pessimistic locking for stock reservation
- **Stock Release**: Release reserved stock when orders are cancelled
- **Low Stock Alerts**: Automatic alerts when stock falls below threshold
- **Event-Driven**: Publishes inventory.reserved, inventory.released, and inventory.low_stock events
- **Datadog APM**: Full distributed tracing and monitoring
- **High Performance**: Built with Rust for maximum performance and safety

## Technology Stack

- **Language**: Rust 1.73+
- **Framework**: Actix-web 4.4
- **Database**: PostgreSQL (via Diesel ORM)
- **Event Streaming**: Redis Streams
- **Observability**: Tracing with tracing-subscriber
- **Build Tool**: Cargo

## API Endpoints

### Reserve Stock
```bash
POST /api/v1/inventory/reserve
Content-Type: application/json

{
  "order_id": "123e4567-e89b-12d3-a456-426614174000",
  "items": [
    {
      "product_id": "123e4567-e89b-12d3-a456-426614174001",
      "quantity": 2
    }
  ]
}

Response: 201 Created
{
  "reservation_id": "123e4567-e89b-12d3-a456-426614174002",
  "order_id": "123e4567-e89b-12d3-a456-426614174000",
  "items": [
    {
      "product_id": "123e4567-e89b-12d3-a456-426614174001",
      "quantity": 2
    }
  ],
  "status": "reserved",
  "expires_at": "2025-11-19T10:45:00"
}
```

### Release Stock
```bash
POST /api/v1/inventory/release
Content-Type: application/json

{
  "order_id": "123e4567-e89b-12d3-a456-426614174000"
}

Response: 200 OK
{
  "order_id": "123e4567-e89b-12d3-a456-426614174000",
  "status": "released",
  "message": "Stock released successfully"
}
```

### Get Product
```bash
GET /api/v1/products/{product_id}

Response: 200 OK
{
  "id": "123e4567-e89b-12d3-a456-426614174001",
  "sku": "PROD-001",
  "name": "Product Name",
  "description": "Product description",
  "price": "99.99",
  "available_quantity": 100,
  "reserved_quantity": 10
}
```

### List Products
```bash
GET /api/v1/products?limit=10&offset=0

Response: 200 OK
[
  {
    "id": "123e4567-e89b-12d3-a456-426614174001",
    "sku": "PROD-001",
    "name": "Product Name",
    "price": "99.99",
    "available_quantity": 100,
    "reserved_quantity": 10
  }
]
```

### Get Inventory
```bash
GET /api/v1/inventory/{product_id}

Response: 200 OK
{
  "id": "123e4567-e89b-12d3-a456-426614174003",
  "product_id": "123e4567-e89b-12d3-a456-426614174001",
  "warehouse_id": "123e4567-e89b-12d3-a456-426614174004",
  "quantity": 100,
  "reserved_quantity": 10,
  "updated_at": "2025-11-19T10:30:00"
}
```

### Update Inventory
```bash
PUT /api/v1/inventory/{product_id}
Content-Type: application/json

{
  "quantity": 150
}

Response: 200 OK
{
  "id": "123e4567-e89b-12d3-a456-426614174003",
  "product_id": "123e4567-e89b-12d3-a456-426614174001",
  "quantity": 150,
  "reserved_quantity": 10
}
```

### Health Check
```bash
GET /health

Response: 200 OK
{
  "service": "inventory-service",
  "version": "1.0.0",
  "status": "healthy"
}
```

## Events Published

### inventory.reserved
Published when stock is successfully reserved for an order.
```json
{
  "event_id": "uuid",
  "event_type": "inventory.reserved",
  "event_version": "1.0",
  "timestamp": "2025-11-19T10:30:00Z",
  "source_service": "inventory-service",
  "data": {
    "reservation_id": "uuid",
    "order_id": "uuid",
    "items": [
      {
        "product_id": "uuid",
        "quantity": 2
      }
    ]
  }
}
```

### inventory.released
Published when reserved stock is released (e.g., order cancelled).

### inventory.low_stock
Published when stock falls below the configured threshold.

## Setup

### Prerequisites
- Rust 1.73+
- PostgreSQL 16+
- Redis 7+

### Local Development
```bash
# Clone repository
cd services/inventory-service

# Copy environment variables
cp .env.example .env

# Build the project
cargo build

# Run the application
cargo run
```

### Docker
```bash
# Build Docker image
docker build -t inventory-service .

# Run with Docker Compose
cd infrastructure
docker-compose up inventory-service
```

## Testing

### Run Unit Tests
```bash
cargo test
```

### Run with Coverage
```bash
cargo tarpaulin --out Html
```

## Environment Variables

See `.env.example` for all configuration options.

## License

MIT

