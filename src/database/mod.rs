use sqlx::{Pool, Sqlite, SqlitePool};
use anyhow::Result;
use std::env;

pub mod migrations;

pub type DbPool = Pool<Sqlite>;

pub async fn create_connection_pool() -> Result<DbPool> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./ndieug_bi.db".to_string());

    let pool = SqlitePool::connect(&database_url).await?;
    
    // Run migrations
    migrations::run_migrations(&pool).await?;
    
    Ok(pool)
}

pub async fn test_connection(pool: &DbPool) -> Result<()> {
    sqlx::query("SELECT 1")
        .fetch_one(pool)
        .await?;
    
    Ok(())
}