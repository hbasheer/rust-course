fn main() {
    let names = vec!["ana", "bo", "cy"];

    for name in &names {
        print!("{name} "); // borrow: names is still usable
    }
    println!();

    for (i, name) in names.iter().enumerate() {
        print!("{i}:{name} ");
    }
    println!();

    for n in (0..10).step_by(3) {
        print!("{n} ");
    }
    println!();

    for n in 1..=6 {
        if n % 2 == 0 {
            continue;
        }
        print!("{n} ");
    }
    println!();

    let mut scores = vec![1, 2, 3];
    for s in &mut scores {
        *s *= 10; // change elements in place
    }
    println!("{scores:?}");
}
