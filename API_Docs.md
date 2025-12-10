# 🛍️ Rust eCommerce Backend API Documentation

## Overview

This API powers a scalable, high-performance **eCommerce backend system**, built with:

* **Rust** + **Actix Web** — for blazing-fast request handling.
* **CockroachDB** (PostgreSQL-compatible) — as the primary transactional database.
* **Redis** — for caching and performance optimization.
* **Kafka** — for event streaming and microservice communication.
* **ClickHouse** — for analytics and reporting.

The backend supports key eCommerce operations including:

* Product management (CRUD)
* User authentication & authorization with JWT
* Order management and inventory handling
* Real-time stock alerts via email
* Sales analytics with multiple time granularity
* Microservice-ready modular architecture

## Authentication

All routes under the `/` namespace are secured using **JWT-based authentication**.

### 🔐 Access Tokens

* Issued on successful login.
* Must be included in the `Authorization` header as a **Bearer Token**.

**Example:**

```
Authorization: Bearer eyJhbGciOiJIUzI1...
```

## Roles & Access Control

There are two main user roles:

* **Admin**: Full access to all routes.
* **Customer**: Can browse products, place orders, and view personal order history.

Role-based access is enforced in middleware and reflected in the API responses.

## Base URL

```
https://your-domain.com/
```

Or locally:

```
http://localhost:8000/
```

---

## 🔐 Authentication Module

### Base Path: `/auth`

Handles user registration and login functionality. This module issues JWTs on successful login for secure access to protected endpoints.

---

### 1. **Register User**

**POST** `/auth/register`

Registers a new user.

#### Request Body

```json
{
  "name": "John Doe",
  "email": "john@example.com",
  "password": "securepassword",
  "role": "customer"  // or "admin"
}
```

* `name`: Required. Full name of the user.
* `email`: Required. Must be a valid and unique email address.
* `password`: Required. Minimum 6–8 characters recommended.
* `role`: Required. One of `"customer"` or `"admin"`.

#### Success Response

**Status**: `201 Created`

```json
{
  "id": "a7f1c7f8-b123-4d2f-afe4-0e42007efb6e",
  "name": "John Doe",
  "email": "john@example.com",
  "password": "$2b$12$....",  // hashed
  "role": "customer",
  "created_at": "2025-06-11T14:28:00Z"
}
```

#### Possible Errors

| Code | Message                  | Description                   |
| ---- | ------------------------ | ----------------------------- |
| 400  | Email already registered | Email is already in use.      |
| 500  | Internal server error    | Bcrypt hashing or DB failure. |

---

### 2. **Login User**

**POST** `/auth/login`

Authenticates a user and returns a JWT token.

#### Request Body

```json
{
  "email": "john@example.com",
  "password": "securepassword"
}
```

#### Success Response

**Status**: `200 OK`

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6..."
}
```

* The token must be passed in `Authorization: Bearer <token>` for all protected routes.

#### Possible Errors

| Code | Message               | Description                    |
| ---- | --------------------- | ------------------------------ |
| 404  | User not found        | No user registered with email. |
| 401  | Invalid password      | Password verification failed.  |
| 500  | Internal server error | JWT creation or DB failure.    |

---

### 3. **Get User Profile**

**GET** `/auth/me`
Returns the currently authenticated user's profile.

> **Authentication Required:** Bearer JWT token in the `Authorization` header.

#### 🔐 Request Headers

```
Authorization: Bearer <your_jwt_token>
```

#### ✅ Success Response

**Status**: `200 OK`

```json
{
  "id": "a7f1c7f8-b123-4d2f-afe4-0e42007efb6e",
  "name": "John Doe",
  "email": "john@example.com",
  "role": "customer",
  "created_at": "2025-06-11T14:28:00Z"
}
```

* `id`: UUID of the user.
* `name`: Full name of the user.
* `email`: Registered email address.
* `role`: User role – either `"admin"` or `"customer"`.
* `created_at`: Timestamp of user registration.

#### ❌ Possible Errors

| Code | Message               | Description                  |
| ---- | --------------------- | ---------------------------- |
| 401  | Unauthorized          | Missing or invalid JWT token |
| 500  | Internal server error | Server or DB-related failure |

---

## 📂 Category Management

### Base Path: `/categories`

This module allows admins to manage product categories in the system. All routes are **protected via JWT-based authentication** and require the user to be authorized (typically an **admin** role).

---

### 1. **Create Category**

**POST** `/categories`

Creates a new product category.

#### Request Body

```json
{
  "name": "Electronics"
}
```

* `name`: Required. Name of the new category (must be unique if enforced at the DB level).

#### Success Response

**Status**: `201 Created`

```json
{
  "id": "e9a63a2f-b4d2-4e8f-8e6e-6b35f2fdc10c",
  "name": "Electronics",
  "created_at": "2025-06-11T12:45:00Z"
}
```

#### Possible Errors

| Code | Message               | Description                       |
| ---- | --------------------- | --------------------------------- |
| 400  | Validation failed     | Invalid or missing category name. |
| 401  | Unauthorized          | JWT missing or invalid.           |
| 500  | Internal server error | SQL/database execution failure.   |

---

### 2. **Get All Categories**

**GET** `/categories`

Retrieves a list of all product categories.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "e9a63a2f-b4d2-4e8f-8e6e-6b35f2fdc10c",
    "name": "Electronics",
    "created_at": "2025-06-11T12:45:00Z"
  },
  {
    "id": "fdcd95e9-6f4b-4a76-b9bb-6a9bc1d7efbd",
    "name": "Fashion",
    "created_at": "2025-06-11T12:50:00Z"
  }
]
```

#### Possible Errors

| Code | Message               | Description                     |
| ---- | --------------------- | ------------------------------- |
| 401  | Unauthorized          | JWT missing or invalid.         |
| 500  | Internal server error | SQL/database execution failure. |

---

### 3. **Get Category by ID**

**GET** `/categories/{id}`

Retrieves a specific category by UUID.

#### Path Parameters

* `id`: UUID of the category.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "e9a63a2f-b4d2-4e8f-8e6e-6b35f2fdc10c",
  "name": "Electronics",
  "created_at": "2025-06-11T12:45:00Z"
}
```

#### Possible Errors

| Code | Message               | Description                          |
| ---- | --------------------- | ------------------------------------ |
| 401  | Unauthorized          | JWT missing or invalid.              |
| 404  | Not Found             | No category exists with provided ID. |
| 500  | Internal server error | SQL/database execution failure.      |

---

### 4. **Update Category**

**PUT** `/categories/{id}`

Updates a category’s name.

#### Path Parameters

* `id`: UUID of the category.

#### Request Body

```json
{
  "name": "Home Appliances"
}
```

* `name`: Optional. If not provided, the name remains unchanged.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "e9a63a2f-b4d2-4e8f-8e6e-6b35f2fdc10c",
  "name": "Home Appliances",
  "created_at": "2025-06-11T12:45:00Z"
}
```

#### Possible Errors

| Code | Message               | Description                          |
| ---- | --------------------- | ------------------------------------ |
| 401  | Unauthorized          | JWT missing or invalid.              |
| 404  | Not Found             | No category exists with provided ID. |
| 500  | Internal server error | SQL/database execution failure.      |

---

### 5. **Delete Category**

**DELETE** `/categories/{id}`

Deletes a category from the system.

#### Path Parameters

* `id`: UUID of the category.

#### Success Response

**Status**: `204 No Content`

No body is returned.

#### Possible Errors

| Code | Message               | Description                          |
| ---- | --------------------- | ------------------------------------ |
| 401  | Unauthorized          | JWT missing or invalid.              |
| 404  | Not Found             | No category exists with provided ID. |
| 500  | Internal server error | SQL/database execution failure.      |

---

## 🛍️ Product Management

### Base Path: `/products`

This module enables authenticated users (typically **admins**) to perform CRUD operations on products. It includes **Redis caching** to improve the performance of listing products.

---

> Requires JWT Authentication

### 1. **Create Product**

**POST** `/products`

Creates a new product entry.

#### Request Body

```json
{
  "name": "iPhone 14 Pro",
  "description": "Latest Apple flagship smartphone",
  "price": 1299.99,
  "stock_quantity": 100,
  "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72"
}
```

#### Success Response

**Status**: `201 Created`

```json
{
  "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
  "name": "iPhone 14 Pro",
  "description": "Latest Apple flagship smartphone",
  "price": 1299.99,
  "stock_quantity": 100,
  "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72",
  "created_at": "2025-06-11T15:15:00Z"
}
```

#### Side Effects

* Redis product cache (`products:all`) is invalidated after creation.

#### Possible Errors

| Code | Message               | Description                           |
| ---- | --------------------- | ------------------------------------- |
| 400  | Invalid request body  | Missing or invalid fields in request. |
| 401  | Unauthorized          | JWT token is missing or invalid.      |
| 500  | Internal server error | DB failure or Redis error.            |

---

### 2. **Update Product**

**PUT** `/products/{id}`

Updates a product. Any field can be selectively updated.

#### Path Parameters

* `id`: UUID of the product.

#### Request Body (example: partial update)

```json
{
  "price": 1099.99,
  "stock_quantity": 120
}
```

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
  "name": "iPhone 14 Pro",
  "description": "Latest Apple flagship smartphone",
  "price": 1099.99,
  "stock_quantity": 120,
  "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72",
  "created_at": "2025-06-11T15:15:00Z"
}
```

#### Side Effects

* Redis cache is invalidated after update.

#### Possible Errors

| Code | Message               | Description                   |
| ---- | --------------------- | ----------------------------- |
| 401  | Unauthorized          | JWT token missing or invalid. |
| 404  | Not Found             | Product ID does not exist.    |
| 500  | Internal server error | DB or Redis failure.          |

---

### 3. **Delete Product**

**DELETE** `/products/{id}`

Deletes a product by its UUID.

#### Path Parameters

* `id`: UUID of the product.

#### Success Response

**Status**: `204 No Content`

No body is returned.

#### Side Effects

* Redis product cache is invalidated.

#### Possible Errors

| Code | Message               | Description                      |
| ---- | --------------------- | -------------------------------- |
| 401  | Unauthorized          | JWT token missing or invalid.    |
| 404  | Not Found             | No product exists with given ID. |
| 500  | Internal server error | SQL or Redis execution failure.  |

---

### 4. **Restore Deleted Product**

**POST** `/products/{id}/restore`

Restores a previously deleted (inactive) product.

#### Path Parameters

* `id`: UUID of the product to restore.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
  "name": "iPhone 14 Pro",
  "description": "Latest Apple flagship smartphone",
  "price": 1299.99,
  "stock_quantity": 100,
  "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72",
  "status": "active",
  "restored_at": "2025-06-18T12:00:00Z"
}
```

#### Possible Errors

| Code | Message               | Description                       |
| ---- | --------------------- | --------------------------------- |
| 401  | Unauthorized          | JWT token missing or invalid.     |
| 404  | Not Found             | Product not found or not deleted. |
| 500  | Internal server error | DB operation failed.              |

---

### 5. **Get Inactive Products**

**GET** `/inactive`

Returns all soft-deleted (inactive) products.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "5c3f6c99-a21e-4f0d-80e1-ea72b5fd72c9",
    "name": "Samsung Galaxy S22",
    "description": "Flagship Android phone",
    "price": 899.99,
    "stock_quantity": 0,
    "category_id": "f8427b9d-51c6-4116-b4e7-9d245cce6a91",
    "status": "inactive",
    "deleted_at": "2025-06-17T10:30:00Z"
  }
]
```

#### Possible Errors

| Code | Message               | Description                   |
| ---- | --------------------- | ----------------------------- |
| 401  | Unauthorized          | JWT token missing or invalid. |
| 500  | Internal server error | Query execution failure.      |

---

> Not Requires JWT Authentication

### 6. **Get All Products**

**GET** `/products`

Retrieves all products in the system.

#### Caching Behavior

* Attempts to serve from Redis (`products:all`).
* If cache is empty or expired, fetches from the DB and caches it.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
    "name": "iPhone 14 Pro",
    "description": "Latest Apple flagship smartphone",
    "price": 1299.99,
    "stock_quantity": 100,
    "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72",
    "created_at": "2025-06-11T15:15:00Z"
  }
]
```

#### Possible Errors

| Code | Message               | Description                       |
| ---- | --------------------- | --------------------------------- |
| 401  | Unauthorized          | JWT token is missing or invalid.  |
| 500  | Internal server error | DB query or Redis access failure. |

---

### 7. **Get Product by ID**

**GET** `/products/{id}`

Retrieves a single product by its UUID.

#### Path Parameters

* `id`: UUID of the product.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
  "name": "iPhone 14 Pro",
  "description": "Latest Apple flagship smartphone",
  "price": 1299.99,
  "stock_quantity": 100,
  "category_id": "7a2fcd32-5d61-4eaf-90c7-6a0e1f263e72",
  "created_at": "2025-06-11T15:15:00Z"
}
```

#### Possible Errors

| Code | Message               | Description                          |
| ---- | --------------------- | ------------------------------------ |
| 401  | Unauthorized          | JWT missing or invalid.              |
| 404  | Not Found             | No product exists with the given ID. |
| 500  | Internal server error | DB query failure.                    |

---

### 8. **Filter Product**

**GET** `/products/filter`

Returns a filtered list of products based on optional query parameters.

#### Query Parameters (example)

* `min_price`: Minimum price.
* `max_price`: Maximum price.
* `category_id`: UUID of category.
* `in_stock`: `true` or `false`.

**Example Request:**

```
GET /products/filter?min_price=500&max_price=1500&in_stock=true
```

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
    "name": "iPhone 14 Pro",
    "price": 1299.99,
    "stock_quantity": 100
  }
]
```

#### Possible Errors

| Code | Message               | Description                  |
| ---- | --------------------- | ---------------------------- |
| 500  | Internal server error | Invalid filters or DB error. |

---

### 9. **Search Product**

**GET** `/products/search`

Returns a filtered list of products based on optional query parameters.

#### Query Parameters (example)

* `query`: keyword

**Example Request:**

```
GET /search/query=iPhone
```

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "2b37bc99-4c17-4b1a-8895-34c4c92f728b",
    "name": "iPhone 14 Pro",
    "price": 1299.99,
    "stock_quantity": 100
  }
]
```

#### Possible Errors

| Code | Message               | Description                  |
| ---- | --------------------- | ---------------------------- |
| 500  | Internal server error | Invalid filters or DB error. |

---

## 📦 Order Management

### Base Path: `/orders`

Handles order creation, retrieval, updating, and cancellation. Requires **JWT-based authentication**. Customers can create and view their own orders; Admins can view and manage all orders.

---

### 1. **Create Order**

**POST** `/orders`

Creates a new order for the authenticated user.

#### Request Body

```json
{
  "items": [
    {
      "product_id": "8c6f55f2-4c41-4d6a-9c58-0e5439fd5d4a",
      "quantity": 2
    },
    {
      "product_id": "4f702fae-9cde-4a88-b92e-e03f3286e234",
      "quantity": 1
    }
  ]
}
```

* `product_id`: UUID of the product.
* `quantity`: Required. Must be greater than zero.

#### Success Response

**Status**: `201 Created`

```json
{
  "order": {
    "id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
    "user_id": "a7f1c7f8-b123-4d2f-afe4-0e42007efb6e",
    "status": "pending",
    "total_amount": "349.97",
    "created_at": "2025-06-11T14:50:00Z"
  },
  "items": [
    {
      "id": "6a4f06fa-1d02-4b2d-a685-e81e3e1bdf85",
      "order_id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
      "product_id": "8c6f55f2-4c41-4d6a-9c58-0e5439fd5d4a",
      "quantity": 2,
      "price": "99.99"
    },
    {
      "id": "bd2dbb88-c8bc-4f21-a5ab-0898ae7a5d3f",
      "order_id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
      "product_id": "4f702fae-9cde-4a88-b92e-e03f3286e234",
      "quantity": 1,
      "price": "149.99"
    }
  ]
}
```

#### Possible Errors

| Code | Message               | Description                              |
| ---- | --------------------- | ---------------------------------------- |
| 400  | Invalid product ID    | Product doesn't exist or is inactive.    |
| 400  | Insufficient stock    | Requested quantity exceeds availability. |
| 401  | Unauthorized          | JWT missing or invalid.                  |
| 500  | Internal server error | DB transaction or Kafka failure.         |

---

### 2. **Get All Orders (Admin Only)**

**GET** `/orders`

Retrieves all orders in the system. Requires **admin** role.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
    "user_id": "a7f1c7f8-b123-4d2f-afe4-0e42007efb6e",
    "status": "pending",
    "total_amount": "349.97",
    "created_at": "2025-06-11T14:50:00Z"
  },
  ...
]
```

#### Possible Errors

| Code | Message               | Description             |
| ---- | --------------------- | ----------------------- |
| 401  | Unauthorized          | JWT missing or invalid. |
| 403  | Forbidden             | Only admins can access. |
| 500  | Internal server error | DB query failure.       |

---

### 3. **Get Orders by Current User**

**GET** `/orders/user`

Returns all orders placed by the authenticated user.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
    "status": "pending",
    "total_amount": "349.97",
    "created_at": "2025-06-11T14:50:00Z"
  },
  ...
]
```

#### Possible Errors

| Code | Message               | Description             |
| ---- | --------------------- | ----------------------- |
| 401  | Unauthorized          | JWT missing or invalid. |
| 500  | Internal server error | DB query failure.       |

---

### 4. **Get Order by ID of current user**

**GET** `/orders/user/{id}`

Fetches a specific order. Admins can view any order; customers can only view their own.

#### Path Parameters

* `id`: UUID of the order.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "fbcde379-7e0d-4f2b-96a3-caf9bb16dc34",
  "user_id": "a7f1c7f8-b123-4d2f-afe4-0e42007efb6e",
  "status": "pending",
  "total_amount": "349.97",
  "created_at": "2025-06-11T14:50:00Z",
  "items": [
    {
      "product_id": "8c6f55f2-4c41-4d6a-9c58-0e5439fd5d4a",
      "quantity": 2,
      "price": "99.99"
    }
  ]
}
```

#### Possible Errors

| Code | Message               | Description                              |
| ---- | --------------------- | ---------------------------------------- |
| 401  | Unauthorized          | JWT missing or invalid.                  |
| 403  | Forbidden             | User attempting to view another’s order. |
| 404  | Order not found       | Invalid UUID or no such order exists.    |
| 500  | Internal server error | DB failure.                              |

---

### 5. **Cancel Order for current user**

**PUT** `/orders/{id}/cancel`

Cancels a pending order. Only the user who placed the order (or an admin) can cancel it. Cannot cancel shipped/delivered orders.

#### Path Parameters

* `id`: UUID of the order.

#### Success Response

**Status**: `200 OK`

```json
{
  "message": "Order cancelled successfully."
}
```

#### Possible Errors

| Code | Message                     | Description                          |
| ---- | --------------------------- | ------------------------------------ |
| 401  | Unauthorized                | JWT missing or invalid.              |
| 403  | Forbidden                   | Not authorized to cancel this order. |
| 404  | Order not found             | Order doesn’t exist.                 |
| 409  | Cannot cancel at this stage | Order already shipped/delivered.     |
| 500  | Internal server error       | DB update failure.                   |

---

### 6. **Update Order Status (Admin Only)**

**PUT** `/orders/admin/{id}/status`

Admins can update the status of an order (e.g., to "shipped", "delivered", or "cancelled").

#### Path Parameters

* `id`: UUID of the order.

#### Request Body

```json
{
  "status": "shipped"
}
```

* `status`: Must be one of `pending`, `shipped`, `delivered`, `cancelled`.

#### Success Response

**Status**: `200 OK`

```json
{
  "message": "Order status updated successfully."
}
```

#### Possible Errors

| Code | Message               | Description                           |
| ---- | --------------------- | ------------------------------------- |
| 401  | Unauthorized          | JWT missing or invalid.               |
| 403  | Forbidden             | Only admins can update status.        |
| 404  | Order not found       | Invalid UUID.                         |
| 400  | Invalid status value  | Status is not one of the allowed set. |
| 500  | Internal server error | DB update failure.                    |

---

### 7. **Get Orders by User ID (Admin)**

**GET** `/orders/admin/user/{user_id}`

Retrieves all orders placed by a specific user. This is an **admin-only** endpoint and requires a valid JWT with `admin` role.

#### Path Parameters

* `user_id`: UUID of the user whose orders you want to retrieve.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "id": "f1c72c6a-4e89-4af7-99de-0b4ea5bb78d0",
    "user_id": "f83e89e5-cb70-4f30-a9d5-902b3b0a1d12",
    "status": "processing",
    "total_amount": "1299.99",
    "created_at": "2025-06-11T12:45:00Z"
  },
  ...
]
```

#### Possible Errors

| Code | Message               | Description                         |
| ---- | --------------------- | ----------------------------------- |
| 401  | Unauthorized          | JWT missing, invalid, or not admin. |
| 404  | No orders found       | User has no orders.                 |
| 500  | Internal server error | DB failure.                         |

---

### 8. **Get Order by ID (Admin)**

**GET** `/orders/admin/{id}`

Fetches the full details of a specific order using its ID. **Admin-only route.**

#### Path Parameters

* `id`: UUID of the order to retrieve.

#### Success Response

**Status**: `200 OK`

```json
{
  "id": "f1c72c6a-4e89-4af7-99de-0b4ea5bb78d0",
  "user_id": "f83e89e5-cb70-4f30-a9d5-902b3b0a1d12",
  "status": "shipped",
  "total_amount": "1299.99",
  "created_at": "2025-06-11T12:45:00Z",
  "items": [
    {
      "product_id": "a3bdf34a-bc99-46b7-9231-1d85c53ef6d1",
      "quantity": 2,
      "unit_price": "499.99"
    },
    {
      "product_id": "8ddbe12b-87f5-4553-bb6d-3d0dce6b9b09",
      "quantity": 1,
      "unit_price": "299.99"
    }
  ]
}
```

#### Possible Errors

| Code | Message               | Description                         |
| ---- | --------------------- | ----------------------------------- |
| 401  | Unauthorized          | JWT missing, invalid, or not admin. |
| 404  | Order not found       | No order exists with provided ID.   |
| 500  | Internal server error | DB failure.                         |

---

## 📊 Sales Reports API

All report endpoints are **protected** and require a valid **admin JWT**.

---

### 1. **Daily Sales Report**

**GET** `/reports/sales/daily`

Returns a sales report for the **current day** (from midnight to now).

#### Success Response

**Status**: `200 OK`

```json
{
    "total_sales": "5469.8299999999990177457220852375030517578125",
    "total_orders": 8,
    "average_order_value": "683.7287499999998772182152606546878814697265625",
    "total_products_sold": 17,
    "average_items_per_order": "2.125",
    "new_customer_orders": 0,
    "returning_customer_orders": 8,
    "revenue_by_status": [
        {
            "status": "Pending",
            "revenue": 3259.8799999999997
        },
        {
            "status": "Processing",
            "revenue": 39.99
        },
        {
            "status": "Cancelled",
            "revenue": 39.99
        },
        {
            "status": "cancelled",
            "revenue": 2129.9700000000003
        }
    ],
    "most_cancelled_products": [
        {
            "product_name": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "cancel_count": 1
        }
    ],
    "top_selling_products": [
        {
            "product_id": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "total_quantity_sold": 5
        },
        {
            "product_id": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "total_quantity_sold": 5
        },
        {
            "product_id": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "total_quantity_sold": 3
        },
        {
            "product_id": "3249677a-cd24-4051-93fb-98a8f9db45ee",
            "total_quantity_sold": 2
        },
        {
            "product_id": "fb3d5c02-0e3b-4d2e-9a1d-e34f3f66a936",
            "total_quantity_sold": 1
        }
    ],
    "start_date": "2025-06-11T00:00:00+00:00",
    "end_date": "2025-06-12T00:00:00+00:00"
}
```

#### Error Responses

| Code | Message               | Description                         |
| ---- | --------------------- | ----------------------------------- |
| 401  | Unauthorized          | Admin JWT required                  |
| 500  | Internal Server Error | ClickHouse failure or data mismatch |

---

### 2. **Weekly Sales Report**

**GET** `/reports/sales/weekly`

Covers the **last 7 days** including today.

> Internally runs from `now - 7 days` to `tomorrow at 00:00`.

#### Response format

```json
{
    "total_sales": "22028.2300000000032014213502407073974609375",
    "total_orders": 57,
    "average_order_value": "386.4601754385965473933570217667964466831140350877192982456140350877192982456140350877192982456140351",
    "total_products_sold": 177,
    "average_items_per_order": "3.105263157894736842105263157894736842105263157894736842105263157894736842105263157894736842105263158",
    "new_customer_orders": 0,
    "returning_customer_orders": 57,
    "revenue_by_status": [
        {
            "status": "Shipped",
            "revenue": 819.97
        },
        {
            "status": "Pending",
            "revenue": 16598.529999999995
        },
        {
            "status": "Processing",
            "revenue": 299.94
        },
        {
            "status": "Cancelled",
            "revenue": 1919.8700000000001
        },
        {
            "status": "Delivered",
            "revenue": 159.97
        },
        {
            "status": "cancelled",
            "revenue": 2229.95
        }
    ],
    "most_cancelled_products": [
        {
            "product_name": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "cancel_count": 9
        },
        {
            "product_name": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "cancel_count": 6
        },
        {
            "product_name": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "cancel_count": 2
        }
    ],
    "top_selling_products": [
        {
            "product_id": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "total_quantity_sold": 74
        },
        {
            "product_id": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "total_quantity_sold": 55
        },
        {
            "product_id": "3249677a-cd24-4051-93fb-98a8f9db45ee",
            "total_quantity_sold": 16
        },
        {
            "product_id": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "total_quantity_sold": 13
        },
        {
            "product_id": "43d66eed-6a18-4ef2-a4f7-c15329736a57",
            "total_quantity_sold": 4
        }
    ],
    "start_date": "2025-06-04T00:00:00+00:00",
    "end_date": "2025-06-12T00:00:00+00:00"
}
```

---

### 3. **Monthly Sales Report**

**GET** `/reports/sales/monthly`

Covers the **last 30 days** from today.

#### Response format

```json
{
    "total_sales": "22028.2300000000032014213502407073974609375",
    "total_orders": 57,
    "average_order_value": "386.4601754385965473933570217667964466831140350877192982456140350877192982456140350877192982456140351",
    "total_products_sold": 177,
    "average_items_per_order": "3.105263157894736842105263157894736842105263157894736842105263157894736842105263157894736842105263158",
    "new_customer_orders": 0,
    "returning_customer_orders": 57,
    "revenue_by_status": [
        {
            "status": "Shipped",
            "revenue": 819.97
        },
        {
            "status": "Pending",
            "revenue": 16598.529999999995
        },
        {
            "status": "Processing",
            "revenue": 299.94
        },
        {
            "status": "Cancelled",
            "revenue": 1919.8700000000001
        },
        {
            "status": "Delivered",
            "revenue": 159.97
        },
        {
            "status": "cancelled",
            "revenue": 2229.95
        }
    ],
    "most_cancelled_products": [
        {
            "product_name": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "cancel_count": 9
        },
        {
            "product_name": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "cancel_count": 6
        },
        {
            "product_name": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "cancel_count": 2
        }
    ],
    "top_selling_products": [
        {
            "product_id": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "total_quantity_sold": 74
        },
        {
            "product_id": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "total_quantity_sold": 55
        },
        {
            "product_id": "3249677a-cd24-4051-93fb-98a8f9db45ee",
            "total_quantity_sold": 16
        },
        {
            "product_id": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "total_quantity_sold": 13
        },
        {
            "product_id": "43d66eed-6a18-4ef2-a4f7-c15329736a57",
            "total_quantity_sold": 4
        }
    ],
    "start_date": "2025-05-12T00:00:00+00:00",
    "end_date": "2025-06-12T00:00:00+00:00"
}
```

---

### 4. **Yearly Sales Report**

**GET** `/reports/sales/yearly`

Covers the **last 365 days** from today.

#### Response format

```json
{
    "total_sales": "22028.2300000000032014213502407073974609375",
    "total_orders": 57,
    "average_order_value": "386.4601754385965473933570217667964466831140350877192982456140350877192982456140350877192982456140351",
    "total_products_sold": 177,
    "average_items_per_order": "3.105263157894736842105263157894736842105263157894736842105263157894736842105263157894736842105263158",
    "new_customer_orders": 0,
    "returning_customer_orders": 57,
    "revenue_by_status": [
        {
            "status": "Shipped",
            "revenue": 819.97
        },
        {
            "status": "Pending",
            "revenue": 16598.529999999995
        },
        {
            "status": "Processing",
            "revenue": 299.94
        },
        {
            "status": "Cancelled",
            "revenue": 1919.8700000000001
        },
        {
            "status": "Delivered",
            "revenue": 159.97
        },
        {
            "status": "cancelled",
            "revenue": 2229.95
        }
    ],
    "most_cancelled_products": [
        {
            "product_name": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "cancel_count": 9
        },
        {
            "product_name": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "cancel_count": 6
        },
        {
            "product_name": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "cancel_count": 2
        }
    ],
    "top_selling_products": [
        {
            "product_id": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "total_quantity_sold": 74
        },
        {
            "product_id": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "total_quantity_sold": 55
        },
        {
            "product_id": "3249677a-cd24-4051-93fb-98a8f9db45ee",
            "total_quantity_sold": 16
        },
        {
            "product_id": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "total_quantity_sold": 13
        },
        {
            "product_id": "43d66eed-6a18-4ef2-a4f7-c15329736a57",
            "total_quantity_sold": 4
        }
    ],
    "start_date": "2024-06-11T00:00:00+00:00",
    "end_date": "2025-06-12T00:00:00+00:00"
}
```

---

### 5. **Yearly Sales Report**

**GET** `/reports/sales/custom?from=2025-01-01T00:00:00Z&to=2025-06-15T23:59:59Z`

Covers the from to to date provided.

#### Response format

```json
{
    "total_sales": "22028.2300000000032014213502407073974609375",
    "total_orders": 57,
    "average_order_value": "386.4601754385965473933570217667964466831140350877192982456140350877192982456140350877192982456140351",
    "total_products_sold": 177,
    "average_items_per_order": "3.105263157894736842105263157894736842105263157894736842105263157894736842105263157894736842105263158",
    "new_customer_orders": 0,
    "returning_customer_orders": 57,
    "revenue_by_status": [
        {
            "status": "Shipped",
            "revenue": 819.97
        },
        {
            "status": "Pending",
            "revenue": 16598.529999999995
        },
        {
            "status": "Processing",
            "revenue": 299.94
        },
        {
            "status": "Cancelled",
            "revenue": 1919.8700000000001
        },
        {
            "status": "Delivered",
            "revenue": 159.97
        },
        {
            "status": "cancelled",
            "revenue": 2229.95
        }
    ],
    "most_cancelled_products": [
        {
            "product_name": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "cancel_count": 9
        },
        {
            "product_name": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "cancel_count": 6
        },
        {
            "product_name": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "cancel_count": 2
        }
    ],
    "top_selling_products": [
        {
            "product_id": "e703e579-4096-439b-8f4a-9abadf6aec21",
            "total_quantity_sold": 74
        },
        {
            "product_id": "c6212d67-deed-4c0e-8dd6-220246ca8b29",
            "total_quantity_sold": 55
        },
        {
            "product_id": "3249677a-cd24-4051-93fb-98a8f9db45ee",
            "total_quantity_sold": 16
        },
        {
            "product_id": "19b289af-6459-4e66-9d69-6677bf76c2b8",
            "total_quantity_sold": 13
        },
        {
            "product_id": "43d66eed-6a18-4ef2-a4f7-c15329736a57",
            "total_quantity_sold": 4
        }
    ],
    "start_date": "2024-06-11T00:00:00+00:00",
    "end_date": "2025-06-12T00:00:00+00:00"
}
```
---

## 🔍 Admin Dashboard Endpoints

These endpoints are intended for **admin users** and provide insight into the overall system performance and inventory status.

### Authentication Required

All routes below require a **valid JWT** and the user must have the **admin role**.

---

### 1. **Dashboard Metrics**

**GET** `/dashboard`

Returns key analytics and recent activity for the admin dashboard.

#### Description

This endpoint returns:

* Total sales value from all orders.
* Count of users who placed an order in the last 30 days.
* Number of products that are low on stock (stock < 10).
* Top 5 customers by total spending.

#### Success Response

**Status**: `200 OK`

```json
{
  "total_sales": "251399.75",
  "active_users": 38,
  "low_stock_count": 4,
  "top_customers": [
    {
      "user_id": "3b1d6f76-a8a0-4e70-9e9c-45e7e34d64b4",
      "name": "Alice Johnson",
      "email": "alice@example.com",
      "total_spent": "10500.00"
    },
    {
      "user_id": "d18c6b2a-b1f1-41d3-8c58-745b5a15e5a0",
      "name": "Bob Smith",
      "email": "bob@example.com",
      "total_spent": "9800.00"
    }
  ]
}
```

#### Possible Errors

| Code | Message               | Description                              |
| ---- | --------------------- | ---------------------------------------- |
| 401  | Unauthorized          | JWT token is missing or invalid          |
| 403  | Forbidden             | Authenticated user is not an admin       |
| 500  | Internal server error | DB query failure or other internal error |

---

### 2. **Low Stock Alerts**

**GET** `/stock-alerts`

Returns all products with low stock (`stock_quantity < 10`) that are currently active.

#### Success Response

**Status**: `200 OK`

```json
[
  {
    "product_id": "8e0d19c2-1b4d-4e3f-a1c7-2ad6e8162b70",
    "name": "Samsung Galaxy S21",
    "stock_quantity": 3
  },
  {
    "product_id": "26d6c9f7-0b3f-4a91-a2f1-df5b1e04e888",
    "name": "Boat AirDopes",
    "stock_quantity": 8
  }
]
```

#### Possible Errors

| Code | Message               | Description                              |
| ---- | --------------------- | ---------------------------------------- |
| 401  | Unauthorized          | JWT token is missing or invalid          |
| 403  | Forbidden             | Authenticated user is not an admin       |
| 500  | Internal server error | DB query failure or other internal error |

---