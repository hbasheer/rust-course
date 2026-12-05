fn length(s: &str) -> usize {
    s.len() // reads through a shared reference
}

fn shout(s: &mut String) {
    s.push('!'); // changes through a mutable reference
}

fn main() {
    let mut name = String::from("ana");

    let r1 = &name;
    let r2 = &name; // any number of shared borrows at once
    println!("{} {} {}", r1, r2, length(&name));

    shout(&mut name); // one mutable borrow, after the shared ones are done
    println!("{name}");

    let r3 = &mut name;
    r3.push('?');
    println!("{r3}"); // last use of r3: the borrow ends here
    println!("{name}"); // so name is usable again

    let mut nums = vec![1, 2, 3];
    if let Some(first) = nums.first_mut() {
        *first = 100; // * dereferences to reach the value
    }
    let total: i32 = nums.iter().sum();
    println!("{nums:?} total {total}");
}
