fn find_user(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("ana"),
        2 => Some("bo"),
        _ => None,
    }
}

fn main() {
    let a = find_user(1);
    let z = find_user(9);

    println!("{a:?} {z:?}");
    println!("unwrap_or: {}", z.unwrap_or("guest"));
    println!("map: {:?}", a.map(|name| name.len()));
    println!("is_some: {} is_none: {}", a.is_some(), z.is_none());

    if let Some(name) = a {
        println!("found {name}");
    }
    let Some(name) = find_user(2) else {
        println!("not found");
        return;
    };
    println!("let-else gave {name}");
}
