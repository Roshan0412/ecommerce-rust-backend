use bigdecimal::{BigDecimal};
use sqlx::{PgPool, Error};
use uuid::Uuid;
use chrono::Utc;

use crate::models::order::{Order, OrderStatus, CreateOrderItemInput, OrderEvent, OrderItemEvent, validate_create_order_items};
use crate::models::order_item::{OrderItem};
use crate::services::order_event_producer::{produce_order_event, produce_order_item_event};
use crate::services::stock_alert_service::check_and_alert_stock;
use crate::services::redis_service::invalidate_product_cache;
use crate::services::order_mail_service::{notify_user_about_order_action, get_user_email};

pub async fn create_order(
    pool: &PgPool,
    user_id: Uuid,
    items: Vec<CreateOrderItemInput>,
) -> Result<(Order, Vec<OrderItem>), Error> {

    if let Err(e) = validate_create_order_items(&items) {
        return Err(Error::Protocol(format!("Validation failed: {}", e).into()));
    }

    let mut tx = pool.begin().await?;

    let mut total_amount = BigDecimal::from(0);
    let mut created_items = Vec::new();

    for item in &items {
        let product = sqlx::query!(
            "SELECT price, stock_quantity FROM products WHERE id = $1 AND is_active = TRUE",
            item.product_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| Error::Protocol("Product not found or inactive".into()))?;

        if product.stock_quantity < item.quantity {
            return Err(Error::Protocol("Insufficient stock".into()));
        }

        let item_total = &product.price * BigDecimal::from(item.quantity);
        total_amount += &item_total;
    }

    let order = sqlx::query_as::<_, Order>(
        "INSERT INTO orders (user_id, total_amount, status, created_at) \
         VALUES ($1, $2, 'pending', now()) RETURNING *"
    )
    .bind(user_id)
    .bind(&total_amount)
    .fetch_one(&mut *tx)
    .await?;

    for item in items {
        let product = sqlx::query!(
            "SELECT price FROM products WHERE id = $1 AND is_active = TRUE",
            item.product_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| Error::Protocol("Product not found or inactive".into()))?;

        sqlx::query!(
            "UPDATE products SET stock_quantity = stock_quantity - $1 \
             WHERE id = $2 AND stock_quantity >= $1 AND is_active = TRUE",
            item.quantity,
            item.product_id
        )
        .execute(&mut *tx)
        .await?;

        let price = product.price.clone();

        let order_item = sqlx::query_as::<_, OrderItem>(
            "INSERT INTO order_items (order_id, product_id, quantity, price_at_order_time, created_at) \
             VALUES ($1, $2, $3, $4, now()) RETURNING *"
        )
        .bind(order.id)
        .bind(item.product_id)
        .bind(item.quantity)
        .bind(product.price)
        .fetch_one(&mut *tx)
        .await?;

        created_items.push(order_item);

        let order_item_event = OrderItemEvent {
            order_id: order.id,
            product_id: item.product_id,
            quantity: item.quantity as u32,
            price_at_order: price.round(2),
            status: order.status.to_string(),
            created_at: Utc::now(),
        };

        if let Err(e) = produce_order_item_event(order_item_event).await {
            eprintln!("Failed to produce order item event: {}", e);
        }
    }

    tx.commit().await?;

    let pool_clone = pool.clone();
    for item in &created_items {
        let product_id = item.product_id;
        let pool_for_task = pool_clone.clone();
        
        tokio::spawn(async move {
            if let Err(e) = check_and_alert_stock(&pool_for_task, product_id).await {
                eprintln!("Stock alert event production failed for product {}: {}", product_id, e);
            }
        });
    }

    let order_event = OrderEvent {
        order_id: order.id,
        user_id,
        total_amount: total_amount.round(2),
        status: order.status.to_string(),
        is_new_customer: false,
        created_at: Utc::now(),
    };

    if let Err(e) = produce_order_event(order_event).await {
        eprintln!("Failed to produce order event: {}", e);
    }

    if let Err(e) = invalidate_product_cache().await {
        eprintln!("Failed to remove cache after ordering product :: {}", e);
    }

    let order_cloned = order.clone();
    let pool_cloned = pool.clone();
    let user_id_cloned = user_id;

    tokio::spawn(async move {
        if let Ok(email) = get_user_email(&pool_cloned, user_id_cloned).await {
            if let Err(e) = notify_user_about_order_action(&order_cloned, "placed", &email).await {
                eprintln!("Failed to send order placed email: {}", e);
            }
        }
    });

    Ok((order, created_items))
}

pub async fn get_user_orders(pool: &PgPool, user_id: Uuid) -> Result<Vec<Order>, Error> {
    sqlx::query_as("SELECT * FROM orders WHERE user_id = $1 ORDER BY created_at DESC")
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn get_user_order_with_items(
    pool: &PgPool,
    user_id: Uuid,
    order_id: Uuid,
) -> Result<(Order, Vec<OrderItem>), Error> {
    let order = sqlx::query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1 AND user_id = $2"
    )
        .bind(order_id)
        .bind(user_id)
        .fetch_one(pool)
        .await?;

    let items = sqlx::query_as::<_, OrderItem>(
        "SELECT * FROM order_items WHERE order_id = $1"
    )
        .bind(order_id)
        .fetch_all(pool)
        .await?;

    Ok((order, items))
}

pub async fn cancel_order(
    pool: &PgPool,
    user_id: Uuid,
    order_id: Uuid,
) -> Result<Order, Error> {
    let mut tx = pool.begin().await?;

    let order = sqlx::query_as::<_, Order>(
        "UPDATE orders SET status = 'cancelled', updated_at = now() \
         WHERE id = $1 AND user_id = $2 AND status IN ('pending', 'shipped') \
         RETURNING *"
    )
    .bind(order_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;

    let items = sqlx::query!(
        "SELECT product_id, quantity FROM order_items WHERE order_id = $1",
        order_id
    )
    .fetch_all(&mut *tx)
    .await?;

    for item in items {
        sqlx::query!(
            "UPDATE products SET stock_quantity = stock_quantity + $1 WHERE id = $2",
            item.quantity,
            item.product_id
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let order_event = OrderEvent {
        order_id: order.id,
        user_id: order.user_id,
        total_amount: order.total_amount.round(2),
        status: "cancelled".to_string(),
        is_new_customer: false, 
        created_at: Utc::now(), 
    };

    if let Err(e) = produce_order_event(order_event).await {
        eprintln!("Failed to produce order cancellation event: {}", e);
    }

    let order_items = sqlx::query!(
        "SELECT product_id, quantity, price_at_order_time FROM order_items WHERE order_id = $1",
        order_id
    )
    .fetch_all(pool)
    .await?;

    for item in order_items {
        let order_item_event = OrderItemEvent {
            order_id,
            product_id: item.product_id,
            quantity: item.quantity as u32,
            price_at_order: item.price_at_order_time.round(2),
            status: "cancelled".to_string(),
            created_at: Utc::now(),
        };

        if let Err(e) = produce_order_item_event(order_item_event).await {
            eprintln!("Failed to produce order item cancellation event: {}", e);
        }
    }

    if let Err(e) = invalidate_product_cache().await{
        eprintln!("Failed to remove cache after ordering product :: {}", e);
    }

    let order_cloned = order.clone();
    let pool_cloned = pool.clone();
    let user_id_cloned = user_id;

    tokio::spawn(async move {
        if let Ok(email) = get_user_email(&pool_cloned, user_id_cloned).await {
            if let Err(e) = notify_user_about_order_action(&order_cloned, "cancelled", &email).await {
                eprintln!("Failed to send order placed email: {}", e);
            }
        }
    });

    Ok(order)
}

pub async fn get_all_orders(pool: &PgPool) -> Result<Vec<Order>, Error> {
    sqlx::query_as("SELECT * FROM orders ORDER BY created_at DESC")
        .fetch_all(pool)
        .await
}

pub async fn get_orders_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Order>, Error> {
    sqlx::query_as("SELECT * FROM orders WHERE user_id = $1 ORDER BY created_at DESC")
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn get_order_with_items(
    pool: &PgPool,
    order_id: Uuid,
) -> Result<(Order, Vec<OrderItem>), Error> {
    let order = sqlx::query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1"
    )
        .bind(order_id)
        .fetch_one(pool)
        .await?;

    let items = sqlx::query_as::<_, OrderItem>(
        "SELECT * FROM order_items WHERE order_id = $1"
    )
        .bind(order_id)
        .fetch_all(pool)
        .await?;

    Ok((order, items))
}

pub async fn update_order_status(
    pool: &PgPool,
    order_id: Uuid,
    status: OrderStatus,
) -> Result<Order, Error> {
    let mut tx = pool.begin().await?;

    let current_status: (String,) = sqlx::query_as(
        "SELECT status FROM orders WHERE id = $1"
    )
    .bind(order_id)
    .fetch_one(&mut *tx)
    .await?;

    if current_status.0 != status.to_string()
        && current_status.0 != "cancelled"
        && current_status.0 != "delivered"
    {
        if status == OrderStatus::Cancelled {
            
            let items = sqlx::query!(
                "SELECT product_id, quantity FROM order_items WHERE order_id = $1",
                order_id
            )
            .fetch_all(&mut *tx)
            .await?;

            for item in items {
                sqlx::query!(
                    "UPDATE products SET stock_quantity = stock_quantity + $1 WHERE id = $2",
                    item.quantity,
                    item.product_id
                )
                .execute(&mut *tx)
                .await?;
            }
        }

        let order = sqlx::query_as::<_, Order>(
            "UPDATE orders SET status = $1, updated_at = now() \
             WHERE id = $2 RETURNING *"
        )
        .bind(status)
        .bind(order_id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        let order_event = OrderEvent {
            order_id: order.id,
            user_id: order.user_id,
            total_amount: order.total_amount.round(2),
            status: order.status.to_string(),
            is_new_customer: false,
            created_at: Utc::now(),
        };

        if let Err(e) = produce_order_event(order_event).await {
            eprintln!("Failed to produce order status update event: {}", e);
        }

        let order_items = sqlx::query!(
            "SELECT product_id, quantity, price_at_order_time FROM order_items WHERE order_id = $1",
            order_id
        )
        .fetch_all(pool)
        .await?;

        for item in order_items {
            let order_item_event = OrderItemEvent {
                order_id,
                product_id: item.product_id,
                quantity: item.quantity as u32,
                price_at_order: item.price_at_order_time.round(2),
                status: order.status.to_string(),
                created_at: Utc::now(),
            };

            if let Err(e) = produce_order_item_event(order_item_event).await {
                eprintln!("Failed to produce order item status update event: {}", e);
            }
        }

        if let Err(e) = invalidate_product_cache().await{
            eprintln!("Failed to remove cache after ordering product :: {}", e);
        }

        let order_cloned = order.clone();
        let pool_cloned = pool.clone();
        let user_id_cloned = order.user_id;

        tokio::spawn(async move {
            if let Ok(email) = get_user_email(&pool_cloned, user_id_cloned).await {
                if let Err(e) = notify_user_about_order_action(&order_cloned, "status_updated", &email).await {
                    eprintln!("Failed to send order placed email: {}", e);
                }
            }
        });

        Ok(order)
    } else {
        tx.rollback().await?;
        Err(sqlx::Error::RowNotFound.into()) 
    }
}
