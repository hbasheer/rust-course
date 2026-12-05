use sqlx::postgres::PgPoolOptions;

#[derive(Debug, sqlx::FromRow)]
struct Order {
    id: i32,
    customer: String,
    cents: i64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must point at Postgres");
    let pool = PgPoolOptions::new().max_connections(5).connect(&url).await?;

    sqlx::query("DROP TABLE IF EXISTS orders").execute(&pool).await?;
    sqlx::query("CREATE TABLE orders (id SERIAL PRIMARY KEY, customer TEXT NOT NULL, cents BIGINT NOT NULL)").execute(&pool).await?;

    for (customer, cents) in [("ana", 1999_i64), ("bo", 500), ("ana", 750)] {
        sqlx::query("INSERT INTO orders (customer, cents) VALUES ($1, $2)") // Postgres uses $1, $2
            .bind(customer)
            .bind(cents)
            .execute(&pool)
            .await?;
    }

    let big: Vec<Order> = sqlx::query_as("SELECT id, customer, cents FROM orders WHERE cents > $1 ORDER BY id").bind(600_i64).fetch_all(&pool).await?;
    for o in &big {
        println!("order {} by {}: {} cents", o.id, o.customer, o.cents);
    }

    let totals: Vec<(String, i64)> = sqlx::query_as("SELECT customer, SUM(cents)::BIGINT FROM orders GROUP BY customer ORDER BY customer").fetch_all(&pool).await?;
    println!("{totals:?}");
    sqlx::query("DROP TABLE orders").execute(&pool).await?;
    Ok(())
}
