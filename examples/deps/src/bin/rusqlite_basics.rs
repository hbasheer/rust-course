use rusqlite::{Connection, OptionalExtension, Result, params};

#[derive(Debug)]
struct Book {
    id: i64,
    title: String,
    year: Option<i32>,
}

fn main() -> Result<()> {
    let mut conn = Connection::open_in_memory()?; // or Connection::open("app.db")
    conn.execute_batch(
        "CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT NOT NULL, year INTEGER);
         CREATE INDEX books_year ON books(year);",
    )?;

    conn.execute("INSERT INTO books (title, year) VALUES (?1, ?2)", params!["The Rust Book", 2018])?;
    let id = conn.last_insert_rowid();
    println!("inserted id {id}");

    let tx = conn.transaction()?; // all or nothing
    for (title, year) in [("Zero to Production", Some(2022)), ("Untitled draft", None)] {
        tx.execute("INSERT INTO books (title, year) VALUES (?1, ?2)", params![title, year])?;
    }
    tx.commit()?;

    let mut stmt = conn.prepare("SELECT id, title, year FROM books ORDER BY id")?;
    let books = stmt
        .query_map([], |row| Ok(Book { id: row.get(0)?, title: row.get(1)?, year: row.get(2)? }))?
        .collect::<Result<Vec<_>>>()?;
    for b in &books {
        println!("{} {} {:?}", b.id, b.title, b.year);
    }

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM books WHERE year IS NOT NULL", [], |r| r.get(0))?;
    let missing: Option<String> = conn.query_row("SELECT title FROM books WHERE id = ?1", [99], |r| r.get(0)).optional()?;
    println!("with a year: {count}, book 99: {missing:?}");
    Ok(())
}
