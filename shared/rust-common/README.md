# Event-Driven Common Library (Rust)

Shared Rust library for event-driven microservices.

## Features

- Redis Streams client
- Event envelope with standard format
- Structured logging with tracing
- Async/await support with Tokio

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
event-driven-common = { path = "../shared/rust-common" }
```

## Usage

See individual service implementations for usage examples.

## Building

```bash
cargo build
```

## Testing

```bash
cargo test
```

