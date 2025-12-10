# 🛒 Rust eCommerce Backend API

A scalable, high-performance eCommerce backend built with **Rust**, **Kafka**, **ClickHouse**, **Actix Web**, and **CockroachDB**. Designed for microservice-oriented systems, it supports robust authentication, product and order management, Redis caching, Kafka-powered event streaming, and advanced analytics using ClickHouse.

This project follows a modular and clean architecture to make it production-ready and easy to maintain.

## 🚀 Features

- **🔐 Authentication & Authorization**
  - JWT-based authentication
  - Role-based access control (Admin & Customer)

- **📦 Product Management**
  - Full CRUD operations
  - Redis caching for faster product listing
  - Low stock detection with automated alerts

- **🛒 Order Management**
  - Create, update, cancel, and view orders
  - Stock validation and transactional integrity
  - Linked order items management

- **📧 Email Notifications**
  - Kafka-powered low stock alerts
  - Emails sent to admins when stock falls below threshold

- **📊 Sales Analytics (ClickHouse)**
  - Real-time Kafka event stream of orders
  - ClickHouse stores events for fast analytical queries
  - Reports include revenue, top products, order volume, etc.

- **⚡ Performance & Scalability**
  - Asynchronous, non-blocking Rust backend [Actix-Web]
  - Scalable event pipeline with Kafka producers/consumers

- **🧱 Microservice-Friendly Architecture**
  - Modular codebase
  - Easy to split into services: Auth, Cataogaries, Order, Report, etc

## 🧱 Architecture Overview

```text
Client (Frontend)
   |
   v
API Server (Actix Web)
   |
   |---> CockroachDB (SQLx ORM for persistent data)
   |
   |---> Redis (Cache layer for products)
   |
   |---> Kafka Producer
          |
          |---> stock_alerts topic ---------> Kafka Consumer (Email Service) -----> SMTP (Email Alerts)
          |
          |---> order_events and order_item_event topic ---------> Kafka Consumer (Analytics Pipeline) -----> ClickHouse (Reporting DB)

```

---

## 📂 Folder Structure

```

ecommerce-backend/
├── .env                                         # Environment configuration
├── .gitignore                                   # Git ignore rules
├── Cargo.toml                                   # Rust project manifest
├── README.md                                    # Project documentation
├── docker-compose.yml                           # Docker services: CockroachDB, Redis, Kafka, ClickHouse
├── migrations/                                  # SQLx migration files
│   └── 20250606082940_table_init.sql
├── API Collection/                              # Postman API collection
│   └── rust_ecommerce_collection.json
└── src/
├── lib.rs                                       # Shared state and setup
├── main.rs                                      # Application entry point
├── config/                                      # Configuration loading
│   ├── db.rs
│   └── mod.rs
├── models/                                      # Data models
│   ├── admin_stats.rs
│   ├── category.rs
│   ├── mod.rs
│   ├── order.rs
│   ├── order_item.rs
│   ├── product.rs
│   ├── report.rs
│   ├── stock_alert.rs
│   └── user.rs
├── routes/                                     # Route definitions
│   ├── admin_routes.rs
│   ├── auth_routes.rs
│   ├── category_routes.rs
│   ├── health_check.rs
│   ├── mod.rs
│   ├── order_routes.rs
│   ├── product_routes.rs
│   └── report_routes.rs
├── controllers/                                # HTTP request handlers
│   ├── admin_controller.rs
│   ├── auth_controller.rs
│   ├── category_controller.rs
│   ├── mod.rs
│   ├── order_controller.rs
│   ├── product_controller.rs
│   └── report_controller.rs
├── services/                                   # Core business logic and external services
│   ├── admin_service.rs
│   ├── auth_service.rs
│   ├── category_service.rs
│   ├── email_event_consumer.rs
│   ├── email_event_producer.rs
│   ├── mod.rs
│   ├── order_event_consumer.rs
│   ├── order_event_producer.rs
│   ├── order_mail_service.rs
│   ├── order_service.rs
│   ├── product_service.rs
│   ├── redis_service.rs
│   ├── report_service.rs
│   └── stock_alert_service.rs
├── middleware/                                 # Middleware for authentication, admin checks
│   ├── auth_middleware.rs
│   ├── is_admin.rs
│   └── mod.rs
└── utils/                                      # Utilities (JWT, Redis, Email, etc.)
    ├── email.rs
    ├── jwt.rs
    ├── mod.rs
    └── redis.rs

```

## ⚙️ Getting Started

### 🔧 Prerequisites

Make sure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install)
- [Docker](https://docs.docker.com/get-docker/)
- [sqlx-cli](https://docs.rs/sqlx/latest/sqlx/macro.query.html) (for DB migrations)
  ```bash
  cargo install sqlx-cli
  ```

---

### 🐳 Step 1: Start Services with Docker

Start supporting services like CockroachDB, Redis, Kafka, and ClickHouse:

```bash
docker compose up -d
```

---

### 🛠️ Step 2: Set Environment Variables

Configure your `.env` file in the root of the project:

```env
HOST=127.0.0.1
PORT=5000
DATABASE_URL=postgresql://root@localhost:26257/ecommerce
JWT_SECRET=your_jwt_secret_key
REDIS_URL=redis://localhost:6379/
JWT_SECRET=your_jwt_secret
SMTP_HOST=smtp.example.com
SMTP_USER=your@email.com
SMTP_PASS=your_email_password
```

---

### 🗃️ Step 3: Run Database Migrations

```bash
sqlx migrate run
```

---

### 🚀 Step 4: Run the Application

```bash
cargo run
```

---

### 🧪 Step 5: Test the API

You can use the Postman collection:

* Path: `API Collection/New Collection.postman_collection.json`

Import it into Postman or [Hoppscotch](https://hoppscotch.io) to try endpoints.

## 📡 API Reference


### 🔐 Auth Endpoints

| Method | Endpoint           | Description            |
|--------|--------------------|------------------------|
| POST   | /auth/login        | Login and receive JWT  |
| POST   | /auth/register     | Register a new user    |
| GET    | /auth/me           | Get user profile       |

---

### 🗂️ Category Endpoints

> Requires JWT Authentication

| Method | Endpoint             | Description                  |
|--------|----------------------|------------------------------|
| GET    | /categories          | Get all categories           |
| GET    | /categories/{id}     | Get category by ID           |
| POST   | /categories          | Create a new category        |
| PUT    | /categories/{id}     | Update a category            |
| DELETE | /categories/{id}     | Delete a category            |

---

### 📦 Product Endpoints

> Not Requires JWT Authentication

| Method | Endpoint             | Description                  |
|--------|----------------------|------------------------------|
| GET    | /products            | Get all products             |
| GET    | /products/{id}       | Get product by ID            |
| GET    | /products/search     | Search Product               |
| GET    | /products/filter     | Filter Product               |

> Requires JWT Authentication

| Method | Endpoint               | Description                  |
|--------|------------------------|------------------------------|
| POST   | /products              | Create a new product         |
| PUT    | /products/{id}         | Update a product             |
| DELETE | /products/{id}         | Delete a product / Inactive  |
| POST   | /products/{id}/restore | Restore deleted product      |
| GET    | /inactive              | Get Inactive product         |

---

### 🛒 Order Endpoints

> Requires JWT Authentication  
> Admin routes require admin privileges

#### User Endpoints

| Method | Endpoint                     | Description                           |
|--------|------------------------------|---------------------------------------|
| POST   | /orders                      | Place a new order                     |
| GET    | /orders/user                 | Get orders for logged-in user         |
| GET    | /orders/user/{id}           | Get specific order of user by ID      |
| PUT    | /orders/user/{id}/cancel    | Cancel user's order                   |

#### Admin Endpoints

| Method | Endpoint                              | Description                         |
|--------|----------------------------------------|-------------------------------------|
| GET    | /orders                                | Get all orders                      |
| GET    | /orders/admin/user/{user_id}           | Get all orders for a user (admin)   |
| GET    | /orders/admin/{id}                     | Get specific order (admin)          |
| PUT    | /orders/admin/{id}/status              | Update order status (admin)         |

---

### 📊 Report Endpoints

> Requires JWT Authentication  
> Powered by ClickHouse

| Method | Endpoint               | Description                    |
|--------|------------------------|--------------------------------|
| GET    | /reports/sales/daily   | Daily sales report             |
| GET    | /reports/sales/weekly  | Weekly sales report            |
| GET    | /reports/sales/monthly | Monthly sales report           |
| GET    | /reports/sales/yearly  | Yearly sales report            |
| GET    | /reports/sales/custom  | Custom sales report            |

---

### 🔍 Admin dashboard Endpoints

| Method | Endpoint       | Description          |
|--------|----------------|----------------------|
| GET    | /dashboard     | System Details       |
| GET    | /stock-alerts  | Low stock Alert      |

---

### 🔍 Health Check

| Method | Endpoint   | Description          |
|--------|------------|----------------------|
| GET    | /health    | Check API status     |

---

## 🔁 Kafka & ClickHouse Integration

This project integrates **Apache Kafka** and **ClickHouse** for real-time event processing and analytics.

---

### 📬 Kafka for Email Notifications

- When a stock alert is triggered (e.g., low inventory), a message is **published to Kafka** on the `stock_alerts` topic.
- A **Kafka consumer (`email_event_consumer`)** listens to this topic and sends out emails via SMTP using credentials configured in `.env`.

**Flow:**
```

Low Stock Detected → Kafka (stock_alerts) → Email Consumer → SMTP Email Sent

```

---

### 📊 Kafka for Sales Analytics (ClickHouse)

- Every time a user **places an order**, an event is published to the `order_events` Kafka topic.
- A **Kafka consumer (`order_event_consumer`)** listens for new events and **writes structured data** into **ClickHouse**.

- ClickHouse stores the following:
  - Order metadata (amount, customer ID, status, etc.)
  - Time partitions: day, week, month, year

**Flow:**
```

Order Placed → Kafka (order_events and order_item_events) → Event Consumer → ClickHouse Insert

```

---

### 🧮 ClickHouse Reports

- The `/reports/sales/*` endpoints query ClickHouse to generate:
  - Daily / Weekly / Monthly / Yearly reports
  - Total sales, revenue by status, cancelled products
  - Top selling products, new vs. returning customers

---

### 📂 Kafka Topics Used

| Topic Name     | Producer               | Consumer               | Purpose                        |
|----------------|------------------------|------------------------|--------------------------------|
| `order_events` | Order Service          | ClickHouse Consumer    | Sales Analytics                |
| `stock_alerts` | Stock Alert Service    | Email Consumer         | Inventory Notifications        |

## ⚡ Redis Caching

The system uses **Redis** to cache frequently accessed data and reduce load on the database.

---

### 📦 Cached Resources

#### ✅ Products List
- Endpoint: `GET /api/products`
- Cache Key: `products:all`
- Cached for: 120 seconds
- Logic:
  - On fetch: 
    - If cache hit → return cached result with header `X-Cache: HIT`
    - If cache miss → query DB, store result in Redis, return with `X-Cache: MISS`
  - On product create/update/delete: 
    - The cache is cleared to ensure fresh data is served

---

### 🧰 Redis Usage

| Use Case       | Cache Key       | TTL (seconds) | Invalidation Trigger      |
|----------------|------------------|---------------|----------------------------|
| Product List   | `products:all`   | 150           | On product create/update/delete |

---

### 📍 Redis Setup

- Docker-based setup in `docker-compose.yml`
- Port: `6379`
- Data persistence via volume: `redis_data`

You can view data using tools like:
- Redis CLI:  
  ```bash
  redis-cli GET products:all
  ```

## **📧 Email Notifications on Order**

> **📧 Email Notifications**
>
> * Automated emails using direct SMTP integration (no Kafka involved)
> * Emails sent in real-time when:
>
>   * A user places an order (order confirmation)
>   * A user cancels their order (cancellation confirmation)
>   * An admin updates an order’s status (status update notification)
>   * Stock level drops below threshold (still Kafka-based)

---

**📡 Email Integration Overview**

Replace Kafka-based flow for order-related emails with direct SMTP flow:

#### ✅ Order Email Flow (Direct)

```text
Order Placed / Cancelled / Status Updated
     |
     v
order_mail_service (SMTP logic)
     |
     v
Email sent directly to User / Admin
```

---

## **🛠 API Versioning / Future Enhancements**

A short section like:

## 🚧 Future Enhancements

- API versioning (`/v1`, `/v2`)
- Product image uploads (with S3 or local storage)
- GraphQL interface
- Frontend dashboard

---

## 📬 Contact

For questions, feedback, or collaboration opportunities, feel free to reach out:

* **👤 Author:** Roshan Jha
* **📧 Email:** [roshan.jha@rapidops.co](mailto:roshan.jha@rapidops.co)
* **💻 GitHub:** [github.com](https://github.com/roshanjha0125)
