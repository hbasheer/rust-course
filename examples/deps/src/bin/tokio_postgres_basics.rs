use tokio_postgres::NoTls;

#[tokio::main]
async fn main() -> Result<(), tokio_postgres::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://postgres:rsx@localhost/postgres".into());
    let (client, connection) = tokio_postgres::connect(&url, NoTls).await?;
    tokio::spawn(async move {
        // the connection does the actual I/O; run it in the background
        if let Err(e) = connection.await {
            eprintln!("connection error: {e}");
        }
    });

    client.batch_execute("CREATE TEMP TABLE accounts (id SERIAL PRIMARY KEY, owner TEXT NOT NULL, cents BIGINT NOT NULL)").await?;
    let insert = client.prepare("INSERT INTO accounts (owner, cents) VALUES ($1, $2) RETURNING id").await?;
    for (owner, cents) in [("ana", 1500_i64), ("bo", 250)] {
        let row = client.query_one(&insert, &[&owner, &cents]).await?;
        let id: i32 = row.get(0);
        println!("created account {id} for {owner}");
    }

    for row in client.query("SELECT owner, cents FROM accounts WHERE cents > $1 ORDER BY owner", &[&100_i64]).await? {
        let owner: &str = row.get("owner");
        let cents: i64 = row.get("cents");
        println!("{owner}: {cents}");
    }
    let total: i64 = client.query_one("SELECT SUM(cents)::BIGINT FROM accounts", &[]).await?.get(0);
    println!("total {total}");
    Ok(())
}
