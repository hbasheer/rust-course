fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let arr = [1, 2, 3, 4, 5];
    let v = vec![10, 20, 30];

    println!("{}", sum(&arr)); // array -> slice
    println!("{}", sum(&v)); // Vec -> slice
    println!("{}", sum(&arr[1..3])); // part of an array

    let (left, right) = arr.split_at(2);
    println!("{left:?} {right:?}");
    println!("first={:?} last={:?}", arr.first(), arr.last());
    println!("contains 4: {}", arr.contains(&4));
    for pair in arr.windows(2).take(2) {
        println!("window {pair:?}");
    }
    for chunk in arr.chunks(2) {
        println!("chunk {chunk:?}");
    }
}
