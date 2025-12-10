use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use anyhow::{Result, Context};
use std::time::Duration;
use crate::models::order::{OrderEvent, OrderItemEvent};

pub async fn produce_order_event(event: OrderEvent) -> Result<()> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .set("message.timeout.ms", "30000")
        .set("request.timeout.ms", "30000")
        .create()
        .context("Failed to create Kafka producer")?;

    let payload = serde_json::to_string(&event)
        .context("Failed to serialize order event")?;

    let key = event.order_id.to_string();

    let record = FutureRecord::to("order_events")
        .key(&key)
        .payload(&payload);

    producer
        .send(record, Duration::from_secs(30))
        .await
        .map_err(|(e, _msg)| anyhow::Error::new(e))
        .context("Failed to send order event to Kafka")?;

    Ok(())
}

pub async fn produce_order_item_event(event: OrderItemEvent) -> Result<()> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .set("message.timeout.ms", "30000")
        .set("request.timeout.ms", "30000")
        .create()
        .context("Failed to create Kafka producer")?;

    let payload = serde_json::to_string(&event)
        .context("Failed to serialize order item event")?;

    let key = event.order_id.to_string();

    let record = FutureRecord::to("order_item_events")
        .key(&key)
        .payload(&payload);

    producer
        .send(record, Duration::from_secs(30))
        .await
        .map_err(|(e, _msg)| anyhow::Error::new(e))
        .context("Failed to send order item event to Kafka")?;

    Ok(())
}
