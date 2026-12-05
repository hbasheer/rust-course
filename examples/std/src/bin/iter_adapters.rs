fn main() {
    let nums = [3, 1, 4, 1, 5, 9, 2, 6];

    let evens_squared: Vec<i32> = nums.iter().filter(|&&n| n % 2 == 0).map(|n| n * n).collect();
    println!("evens squared: {evens_squared:?}");

    println!("sum {} max {:?} min {:?}", nums.iter().sum::<i32>(), nums.iter().max(), nums.iter().min());
    println!("count > 3: {}", nums.iter().filter(|&&n| n > 3).count());
    println!("any > 8: {} all positive: {}", nums.iter().any(|&n| n > 8), nums.iter().all(|&n| n > 0));
    println!("find > 4: {:?} position of 5: {:?}", nums.iter().find(|&&n| n > 4), nums.iter().position(|&n| n == 5));

    let product: i32 = nums.iter().take(4).product();
    println!("first four product {product}");
    println!("skip 5: {:?}", nums.iter().skip(5).collect::<Vec<_>>());
    println!("fold: {}", nums.iter().fold(String::new(), |acc, n| acc + &n.to_string()));

    let words = ["apple", "bob", "kiwi"];
    let lengths: Vec<(usize, &str)> = words.iter().map(|w| (w.len(), *w)).collect();
    println!("{lengths:?}");
    let joined = words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join("-");
    println!("{joined}");
}
