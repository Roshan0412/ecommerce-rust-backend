use crate::models::stock_alert::StockAlertEvent;
use anyhow::Result;
use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde_json::to_string;
use std::time::Duration;

pub async fn produce_stock_alert_event(event: StockAlertEvent) -> Result<()> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .create()?;

    let payload = to_string(&event)?;

    producer
        .send(
            FutureRecord::to("low_stock_alerts")
                .payload(&payload)
                .key(&event.product_id.to_string()),
            Duration::from_secs(0),
        )
        .await
        .map_err(|(err, _)| anyhow::anyhow!("Failed to send stock alert event: {}", err))?;

    Ok(())
}
