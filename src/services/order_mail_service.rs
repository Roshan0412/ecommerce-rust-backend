use crate::utils::email::send_email;
use crate::models::order::Order;
use anyhow::Result;
use sqlx::{PgPool, Error};
use uuid::Uuid;

pub async fn notify_user_about_order_action(order: &Order, action: &str, user_email: &str) -> Result<()> {
    let subject = match action {
        "placed" => format!("Order #{} placed successfully!", order.id),
        "cancelled" => format!("Order #{} has been cancelled", order.id),
        "status_updated" => format!("Update on Order #{} status", order.id),
        _ => "Order Notification".to_string(),
    };

    let note = match action {
        "placed" => "Your order has been placed successfully!",
        "cancelled" => "Your order has been cancelled.",
        "status_updated" => "Your order status has been updated.",
        _ => "There is an update on your order.",
    };

    let body = format!(
        r#"
        <html>
        <head>
            <style>
                body {{
                    font-family: Arial, sans-serif;
                    background-color: #f9f9f9;
                    color: #333;
                    padding: 20px;
                }}
                .container {{
                    max-width: 600px;
                    margin: auto;
                    background-color: #fff;
                    padding: 20px;
                    border-radius: 8px;
                    box-shadow: 0 0 10px rgba(0,0,0,0.1);
                }}
                .header {{
                    text-align: center;
                    padding-bottom: 20px;
                    border-bottom: 1px solid #eee;
                }}
                .details {{
                    margin-top: 20px;
                }}
                .details td {{
                    padding: 8px 0;
                }}
                .note {{
                    margin-top: 20px;
                    background-color: #e8f5e9;
                    padding: 15px;
                    border-left: 5px solid #4caf50;
                    border-radius: 4px;
                    color: #2e7d32;
                }}
                .footer {{
                    margin-top: 30px;
                    font-size: 12px;
                    color: #888;
                    text-align: center;
                }}
            </style>
        </head>
        <body>
            <div class="container">
                <div class="header">
                    <h2>Order Notification</h2>
                </div>
                <table class="details">
                    <tr><td><strong>Order ID:</strong></td><td>{}</td></tr>
                    <tr><td><strong>Total Amount:</strong></td><td>₹{}</td></tr>
                    <tr><td><strong>Status:</strong></td><td>{}</td></tr>
                    <tr><td><strong>Created At:</strong></td><td>{}</td></tr>
                </table>
                <div class="note">
                    {}
                </div>
                <div class="footer">
                    Thank you for shopping with us!<br>
                    If you have any questions, contact our support team.
                </div>
            </div>
        </body>
        </html>
        "#,
        order.id,
        order.total_amount,
        order.status,
        order.created_at.format("%Y-%m-%d %H:%M:%S"),
        note
    );

    send_email(user_email, &subject, &body).await?;
    Ok(())
}

pub async fn get_user_email(pool: &PgPool, user_id: Uuid) -> Result<String, Error> {
    let record = sqlx::query!("SELECT email FROM users WHERE id = $1", user_id)
        .fetch_one(pool)
        .await?;
    Ok(record.email)
}
