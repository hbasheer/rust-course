use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;

mod schema {
    // normally generated into src/schema.rs by `diesel print-schema`
    diesel::table! {
        posts (id) {
            id -> Integer,
            title -> Text,
            published -> Bool,
            views -> Integer,
        }
    }
}

use schema::posts;

#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = posts)]
struct Post {
    id: i32,
    title: String,
    published: bool,
    views: i32,
}

#[derive(Insertable)]
#[diesel(table_name = posts)]
struct NewPost<'a> {
    title: &'a str,
    published: bool,
}

fn main() -> QueryResult<()> {
    let conn = &mut SqliteConnection::establish(":memory:").expect("open sqlite");
    diesel::sql_query("CREATE TABLE posts (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, published BOOLEAN NOT NULL, views INTEGER NOT NULL DEFAULT 0)").execute(conn)?;

    let created: Post = diesel::insert_into(posts::table)
        .values(&NewPost { title: "Hello Diesel", published: true })
        .returning(Post::as_returning())
        .get_result(conn)?;
    println!("created {created:?}");

    diesel::insert_into(posts::table)
        .values(&vec![NewPost { title: "Draft", published: false }, NewPost { title: "Second post", published: true }])
        .execute(conn)?;

    diesel::update(posts::table.filter(posts::published.eq(true))).set(posts::views.eq(posts::views + 10)).execute(conn)?;

    let published: Vec<Post> = posts::table
        .filter(posts::published.eq(true)) // checked at compile time against the schema
        .order(posts::id.asc())
        .select(Post::as_select())
        .load(conn)?;
    for p in &published {
        println!("{} {} views={} published={}", p.id, p.title, p.views, p.published);
    }

    let titles: Vec<String> = posts::table.select(posts::title).filter(posts::title.like("%post%")).load(conn)?;
    let drafts: i64 = posts::table.filter(posts::published.eq(false)).count().get_result(conn)?;
    diesel::delete(posts::table.filter(posts::published.eq(false))).execute(conn)?;
    println!("titles with 'post': {titles:?}, drafts before delete: {drafts}");
    Ok(())
}
