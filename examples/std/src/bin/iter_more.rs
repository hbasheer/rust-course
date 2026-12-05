use std::collections::HashMap;

fn main() {
    let names = ["ana", "bo", "cy"];
    let ages = [31, 25, 40];

    let pairs: Vec<_> = names.iter().zip(ages.iter()).collect();
    println!("zip: {pairs:?}");
    let by_name: HashMap<_, _> = names.iter().zip(ages).collect();
    println!("bo is {}", by_name[&"bo"]);

    let nested = vec![vec![1, 2], vec![3], vec![]];
    let flat: Vec<i32> = nested.into_iter().flatten().collect();
    println!("flatten: {flat:?}");

    let chars: Vec<char> = names.iter().flat_map(|n| n.chars()).collect();
    println!("flat_map: {chars:?}");

    let parsed: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
    println!("filter_map: {parsed:?}");
    let all: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("collect into Result: {}", all.is_err());

    let (small, big): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| *n <= 3);
    println!("partition: {small:?} {big:?}");

    let mut sorted = vec![5, 2, 8];
    sorted.sort_by(|a, b| b.cmp(a));
    println!("descending: {sorted:?}");

    let running: Vec<i32> = (1..=4).scan(0, |acc, n| { *acc += n; Some(*acc) }).collect();
    println!("running total: {running:?}");
    for w in [1, 2, 3, 4].windows(2).map(|w| w[1] - w[0]) {
        print!("{w} ");
    }
    println!();
    println!("chain: {:?}", (1..3).chain(7..9).collect::<Vec<_>>());
    println!("rev + step: {:?}", (0..10).rev().step_by(3).collect::<Vec<_>>());
}
