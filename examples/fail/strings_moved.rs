fn consume(s: String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("ferris");
    let n = consume(name); // ownership moves into consume
    println!("{n} {name}"); // error[E0382]: borrow of moved value: `name`
}
