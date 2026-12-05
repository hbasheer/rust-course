const MAX_USERS: u32 = 100_000; // compile-time constant, type required
static GREETING: &str = "hi"; // one fixed address for the whole program

fn main() {
    let x = 5; // immutable by default, type inferred as i32
    let mut count = 0; // mut allows reassignment
    count += x;

    let spaces = "   ";
    let spaces = spaces.len(); // shadowing: a new variable, may change type

    let (a, b) = (1, 2.5); // destructuring

    println!("count={count} spaces={spaces} a={a} b={b}");
    println!("{MAX_USERS} {GREETING}");
}
