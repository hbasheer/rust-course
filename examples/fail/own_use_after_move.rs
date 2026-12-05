fn main() {
    let names = vec![String::from("ana")];
    let moved = names;
    println!("{}", names.len()); // error[E0382]: borrow of moved value: `names`
    println!("{}", moved.len());
}
