use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;

#[derive(Debug, FromRow)]
struct User {
    id: i64,
    email: String,
    name: String,
    active: bool,
}

async fn create_user(pool: &SqlitePool, email: &str, name: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("INSERT INTO users (email, name) VALUES (?, ?) RETURNING id")
        .bind(email) // values are always bound, never formatted into the SQL
        .bind(name)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?.create_if_missing(true);
    let pool = SqlitePoolOptions::new().max_connections(1).connect_with(options).await?; // one connection: the in-memory db lives in it
    sqlx::migrate!("./migrations").run(&pool).await?; // migrations embedded at compile time

    let ana = create_user(&pool, "ana@example.com", "Ana").await?;
    create_user(&pool, "bo@example.com", "Bo").await?;
    println!("created ana with id {ana}");

    let dup = create_user(&pool, "ana@example.com", "Again").await;
    if let Err(sqlx::Error::Database(e)) = &dup {
        println!("duplicate email rejected: unique violation = {}", e.is_unique_violation());
    }

    let mut tx = pool.begin().await?; // a transaction
    sqlx::query("UPDATE users SET active = FALSE WHERE email = ?").bind("bo@example.com").execute(&mut *tx).await?;
    tx.commit().await?;

    let users: Vec<User> = sqlx::query_as("SELECT id, email, name, active FROM users ORDER BY id").fetch_all(&pool).await?;
    for u in &users {
        println!("{} {} <{}> active={}", u.id, u.name, u.email, u.active);
    }

    let one: Option<User> = sqlx::query_as("SELECT * FROM users WHERE id = ?").bind(99_i64).fetch_optional(&pool).await?;
    let active: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE active").fetch_one(&pool).await?;
    println!("user 99: {one:?}, active users: {active}");
    Ok(())
}
