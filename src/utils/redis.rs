use deadpool_redis::{Config, Pool, Connection};
use std::env;
use anyhow::Result;
use once_cell::sync::OnceCell;

static REDIS_POOL: OnceCell<Pool> = OnceCell::new();

pub fn create_redis_pool() -> Result<Pool> {
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379/".to_string());
    let cfg = Config::from_url(redis_url);
    let pool = cfg.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
    Ok(pool)
}

pub fn init_redis() -> Result<()> {
    let pool = create_redis_pool()?;
    REDIS_POOL.set(pool).ok();
    Ok(())
}

pub async fn get_redis_conn() -> Result<Connection> {
    let pool = REDIS_POOL
        .get()
        .ok_or_else(|| anyhow::anyhow!("Redis pool not initialized"))?;
    let conn = pool.get().await?;
    Ok(conn)
}
