fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" }; // if is an expression
    println!("{n} is {kind}");

    for i in 0..3 {
        print!("{i} "); // 0..3 excludes 3
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} "); // 1..=3 includes 3
    }
    println!();

    let mut count = 0;
    while count < 3 {
        count += 1;
    }

    let mut tries = 0;
    let found = loop {
        tries += 1;
        if tries == 4 {
            break tries * 10; // loop can return a value
        }
    };
    println!("count={count} found={found}");

    'outer: for x in 0..3 {
        for y in 0..3 {
            if x + y == 3 {
                println!("first pair {x},{y}");
                break 'outer; // labels break out of nested loops
            }
        }
    }
}
