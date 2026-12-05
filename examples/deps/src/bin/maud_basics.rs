use maud::{DOCTYPE, Markup, PreEscaped, html};

fn layout(title: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head { title { (title) } }
            body { (body) } // (expr) inserts a value, escaped
        }
    }
}

fn product_list(items: &[(&str, u32)]) -> Markup {
    html! {
        ul.products {
            @for (name, stock) in items {
                li.item[*stock == 0] { // class "item" only when out of stock
                    (name)
                    @if *stock == 0 { " (sold out)" } @else { " (" (stock) " left)" }
                }
            }
        }
    }
}

fn main() {
    let page = layout("Shop", html! {
        h1 #title { "Today's products" }
        (product_list(&[("Tea", 3), ("Cup", 0)]))
        p { "User input is escaped: " ("<b>bold</b>") }
        p { (PreEscaped("<em>trusted HTML is not</em>")) }
    });
    println!("{}", page.into_string());
}
