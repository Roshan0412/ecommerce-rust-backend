use crate::models::stock_alert::StockAlertEvent;
use crate::utils::email::send_email;
use anyhow::Result;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;
use serde_json::from_slice;

pub async fn consume_stock_alerts() -> Result<()> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "email-stock-alerts-group")
        .set("bootstrap.servers", "localhost:9092")
        .set("enable.auto.commit", "true")
        .create()?;

    consumer.subscribe(&["low_stock_alerts"])?;

    loop {
        let msg = consumer.recv().await?;
        if let Some(payload) = msg.payload() {
            match from_slice::<StockAlertEvent>(payload) {
                Ok(event) => {

                    let subject = format!("Stock Alert: {}", event.product_name);
                    let body = format!(
                        r#"
                        <html>
                            <head>
                            <style>
                                /* Fallback styles for some clients */
                                body, table, td, p {{
                                    font-family: Arial, sans-serif !important;
                                    color: #333333 !important;
                                }}
                            </style>
                            </head>
                            <body style="margin:0; padding:20px; background-color:#f8f9fa; font-family: Arial, sans-serif; color: #333333;">
                            <table role="presentation" cellpadding="0" cellspacing="0" width="100%" style="max-width:600px; margin:auto; background:#ffffff; border-radius:8px; padding:20px; box-shadow: 0 2px 5px rgba(0,0,0,0.1);">
                                <tr>
                                <td style="padding-bottom: 15px;">
                                    <h2 style="color:#dc3545; margin:0; font-size:24px;">Low Stock Alert</h2>
                                </td>
                                </tr>
                                <tr>
                                <td style="padding-bottom:10px; font-size:16px; line-height:1.6;">
                                    Dear Admin,
                                </td>
                                </tr>
                                <tr>
                                <td style="padding-bottom:10px; font-size:16px; line-height:1.6;">
                                    This is an automated notification to inform you that the stock level for the product 
                                    <strong>{}</strong> 
                                    has dropped below the critical threshold.
                                </td>
                                </tr>
                                <tr>
                                <td style="padding-bottom:10px; font-size:16px; line-height:1.6;">
                                    Current stock: 
                                    <strong>{}</strong> 
                                    unit(s).
                                </td>
                                </tr>
                                <tr>
                                <td style="padding-bottom:10px; font-size:16px; line-height:1.6;">
                                    Please review the inventory and restock as soon as possible to avoid any disruption.
                                </td>
                                </tr>
                                <tr>
                                <td style="padding-bottom:20px; font-size:16px; line-height:1.6;">
                                    Thank you for your prompt attention.
                                </td>
                                </tr>
                                <tr>
                                <td style="font-size:14px; color:#777777; text-align:center; border-top:1px solid #e0e0e0; padding-top:15px;">
                                    Ecommerce System
                                </td>
                                </tr>
                            </table>
                            </body>
                            </html>
                        "#,
                        event.product_name, event.stock_quantity
                    );

                    if let Err(e) = send_email(&event.email, &subject, &body).await {
                        eprintln!("Email send failed to {}: {}", event.email, e);
                    }
                }
                Err(e) => eprintln!("Error parsing Kafka payload: {}", e),
            }
        }
    }
}
