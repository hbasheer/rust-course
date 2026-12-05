#[derive(Debug, Clone, PartialEq, Default)]
struct User {
    name: String,
    email: String,
    active: bool,
    logins: u32,
}

struct Meters(f64); // tuple struct: a named wrapper
struct Marker; // unit struct: no fields

fn main() {
    let name = String::from("ana");
    let ana = User {
        name, // shorthand for name: name
        email: "ana@example.com".to_string(),
        active: true,
        logins: 3,
    };

    let bo = User {
        name: "bo".into(),
        ..ana.clone() // copy the remaining fields from another value
    };

    println!("{} {} {}", ana.name, bo.email, bo.logins);
    println!("{:?}", User::default());
    println!("equal: {}", ana == bo);
    println!("{ana:#?}");

    let d = Meters(12.5);
    println!("{} m", d.0);
    let _m = Marker;
}
