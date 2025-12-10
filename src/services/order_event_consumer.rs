use crate::models::order::{OrderEvent, OrderItemEvent};
use anyhow::{Context, Result};
use clickhouse::Client;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;
use std::time::Duration;
use tokio_stream::StreamExt;

pub async fn consume_and_insert_order_events() -> Result<()> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "order-consumer-group")
        .set("bootstrap.servers", "localhost:9092")
        .set("enable.partition.eof", "false")
        .set("session.timeout.ms", "30000")
        .set("enable.auto.commit", "true")
        .set("auto.commit.interval.ms", "5000")
        .set("auto.offset.reset", "earliest")
        .create()
        .context("Consumer creation failed")?;

    consumer
        .subscribe(&["order_events", "order_item_events"])
        .context("Failed to subscribe to topics")?;

    let ch_client = Client::default()
        .with_url("http://localhost:8123")
        .with_user("default")
        .with_database("ecommerce_analytics");

    let mut message_stream = consumer.stream();

    while let Some(result) = message_stream.next().await {
        match result {
            Ok(message) => {
                if let Some(payload) = message.payload() {
                    match std::str::from_utf8(payload) {
                        Ok(payload_str) => {
                            let topic = message.topic();

                            if topic == "order_events" {
                                match serde_json::from_slice::<OrderEvent>(payload) {
                                    Ok(event) => {
                                        let _ = insert_order_event_to_clickhouse(&ch_client, &event).await;
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to deserialize order event: {}", e);
                                        eprintln!("Raw payload: {}", payload_str);
                                    }
                                }
                            } else if topic == "order_item_events" {
                                match serde_json::from_slice::<OrderItemEvent>(payload) {
                                    Ok(event) => {
                                        let _ = insert_order_item_event_to_clickhouse(&ch_client, &event).await;
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to deserialize order item event: {}", e);
                                        eprintln!("Raw payload: {}", payload_str);
                                    }
                                }
                            } else {
                                eprintln!("Received message from unknown topic: {}", topic);
                            }
                        }
                        Err(e) => {
                            eprintln!("Invalid UTF-8 in payload: {}", e);
                            continue;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Kafka error: {}", e);
                tokio::time::sleep(Duration::from_millis(1000)).await;
            }
        }
    }

    Ok(())
}

async fn insert_order_event_to_clickhouse(client: &Client, event: &OrderEvent) -> Result<()> {
    let rounded_amount = event.total_amount.round(2);
    let event_to_insert = OrderEvent {
        total_amount: rounded_amount,
        ..event.clone()
    };

    let created_at_str = event_to_insert
        .created_at
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    let query = format!(
        "INSERT INTO order_events (order_id, user_id, total_amount, status, is_new_customer, created_at) \
         VALUES ('{}', '{}', {}, '{}', {}, '{}')",
        event_to_insert.order_id,
        event_to_insert.user_id,
        event_to_insert.total_amount.to_string(),
        event_to_insert.status,
        if event_to_insert.is_new_customer {
            "true"
        } else {
            "false"
        },
        created_at_str
    );

    let max_attempts = 3;
    let mut attempt = 1;

    loop {
        match client.query(&query).execute().await {
            Ok(_) => return Ok(()),
            Err(e) => {
                if let clickhouse::error::Error::BadResponse(resp) = &e {
                    eprintln!("ClickHouse response body: {}", resp);
                }
                if attempt >= max_attempts {
                    return Err(
                        anyhow::Error::new(e).context("Max retries reached for order event insert")
                    );
                }
                let delay = Duration::from_secs(1 << attempt);
                tokio::time::sleep(delay).await;
                attempt += 1;
            }
        }
    }
}

async fn insert_order_item_event_to_clickhouse(
    client: &Client,
    event: &OrderItemEvent,
) -> Result<()> {
    let rounded_price = event.price_at_order.round(2);
    let event_to_insert = OrderItemEvent {
        price_at_order: rounded_price,
        ..event.clone()
    };

    let created_at_str = event_to_insert
        .created_at
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    let query = format!(
        "INSERT INTO order_item_events (order_id, product_id, quantity, price_at_order, status, created_at) \
         VALUES ('{}', '{}', {}, {}, '{}', '{}')",
        event_to_insert.order_id,
        event_to_insert.product_id,
        event_to_insert.quantity,
        event_to_insert.price_at_order.to_string(),
        event_to_insert.status,
        created_at_str
    );

    let max_attempts = 3;
    let mut attempt = 1;

    loop {
        match client.query(&query).execute().await {
            Ok(_) => return Ok(()),
            Err(e) => {
                if let clickhouse::error::Error::BadResponse(resp) = &e {
                    eprintln!("ClickHouse response body: {}", resp);
                }
                if attempt >= max_attempts {
                    return Err(anyhow::Error::new(e)
                        .context("Max retries reached for order item event insert"));
                }
                let delay = Duration::from_secs(1 << attempt);
                tokio::time::sleep(delay).await;
                attempt += 1;
            }
        }
    }
}
