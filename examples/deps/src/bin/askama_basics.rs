use askama::Template;

struct Item {
    name: String,
    price_cents: u32,
}

#[derive(Template)]
#[template(
    ext = "html",
    source = r#"<h1>Hello, {{ user }}!</h1>
{% if items.is_empty() -%}
<p>Your cart is empty.</p>
{%- else -%}
<ul>
{%- for item in items %}
  <li>{{ item.name }}: {{ "{:.2}"|format(item.price_cents as f64 / 100.0) }}</li>
{%- endfor %}
</ul>
{%- endif %}
<p>{{ note }}</p>"#
)]
struct CartPage<'a> {
    user: &'a str,
    items: Vec<Item>,
    note: &'a str,
}

fn main() -> askama::Result<()> {
    let page = CartPage {
        user: "Ana",
        items: vec![Item { name: "Tea".into(), price_cents: 450 }, Item { name: "Cup".into(), price_cents: 1299 }],
        note: "<script>alert(1)</script>", // escaped automatically in html templates
    };
    println!("{}", page.render()?);
    println!("---");
    println!("{}", CartPage { user: "Bo", items: vec![], note: "free shipping" }.render()?);
    Ok(())
}
