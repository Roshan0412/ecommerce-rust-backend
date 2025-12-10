use sqlx::PgPool;
use bcrypt::{hash, verify, DEFAULT_COST};
use uuid::Uuid;
use anyhow::{Result, anyhow};
use crate::utils::jwt::create_jwt;
use crate::models::user::{CreateUserRequest, User, UserProfile};

pub async fn register_user(db_pool: &PgPool, payload: CreateUserRequest) -> Result<User> {
    
    let existing_user: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&payload.email)
        .fetch_optional(db_pool)
        .await?;

    if existing_user.is_some() {
        return Err(anyhow!("Email already registered"));
    }

    let hashed_password = hash(&payload.password, DEFAULT_COST)?;

    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (id, name, email, password, role, created_at)
        VALUES ($1, $2, $3, $4, $5, NOW())
        RETURNING id, name, email, password, role, created_at
        "#,
        Uuid::new_v4(),
        payload.name,
        payload.email,
        hashed_password,
        payload.role,
    )
    .fetch_one(db_pool)
    .await?;

    Ok(user)
}

pub async fn login_user(db_pool: &PgPool, email: String, password: String) -> Result<String> {
    let user: Option<User> = sqlx::query_as!(
        User,
        "SELECT id, name, email, password, role, created_at FROM users WHERE email = $1",
        email
    )
    .fetch_optional(db_pool)
    .await?;

    let user = user.ok_or_else(|| anyhow!("User not found"))?;

    if !verify(&password, &user.password)? {
        return Err(anyhow!("Invalid password"));
    }

    let token = create_jwt(user.id, &user.role)?;

    Ok(token)
}


pub async fn user_profile(pool: &PgPool, user_id: Uuid) -> Result<UserProfile> {
    let user = sqlx::query_as::<_, UserProfile>(
        "SELECT id, name, email, role, created_at FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(user)
}