//! Redis Streams client

use anyhow::Result;
use redis::{aio::Connection, AsyncCommands, Client};
use std::collections::HashMap;

pub struct RedisStreamsClient {
    client: Client,
}

impl RedisStreamsClient {
    pub fn new(url: &str) -> Result<Self> {
        let client = Client::open(url)?;
        Ok(Self { client })
    }

    pub async fn get_connection(&self) -> Result<Connection> {
        Ok(self.client.get_async_connection().await?)
    }

    pub async fn publish(
        &self,
        stream: &str,
        payload: &str,
    ) -> Result<String> {
        let mut conn = self.get_connection().await?;
        
        let items: Vec<(&str, &str)> = vec![("payload", payload)];
        
        let message_id: String = conn
            .xadd_maxlen(stream, redis::streams::StreamMaxlen::Approx(10000), "*", &items)
            .await?;
        
        Ok(message_id)
    }
}

