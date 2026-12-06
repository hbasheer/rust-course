#[derive(Debug)]
struct Cart {
    owner: String,
    items: Vec<u32>,
    coupon: Option<&'static str>,
}

#[inline(never)] // keep the function so the debugger can stop in it
fn checkout(cart: &Cart) -> u32 {
    let subtotal: u32 = cart.items.iter().sum();
    let discount = if cart.coupon.is_some() { subtotal / 10 } else { 0 };
    subtotal - discount
}

#[track_caller] // the panic location points at the caller, not here
fn must_be_positive(n: i32) -> i32 {
    if n <= 0 {
        panic!("expected a positive number, got {n}");
    }
    n
}

fn main() {
    let cart = Cart { owner: "ana".into(), items: vec![450, 1299, 300], coupon: Some("WELCOME") };
    let total = dbg!(checkout(&cart)); // dbg! prints file, line, expression and value to stderr, then returns it
    println!("total {total} for {}", cart.owner);
    println!("{cart:#?}"); // pretty Debug output
    println!("called from line {}", std::panic::Location::caller().line());
    must_be_positive(5);
}
