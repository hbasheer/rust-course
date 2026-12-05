fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.extend([30, 40]);
    let mut w = vec![5, 3, 8]; // vec! macro

    println!("{v:?} len={} first={:?}", v.len(), v.first());
    println!("v[1]={} get(9)={:?}", v[1], v.get(9));

    v.insert(0, 1); // shifts the rest right
    let removed = v.remove(1); // shifts the rest left
    let last = v.pop(); // Option, from the end
    println!("removed {removed}, popped {last:?}, now {v:?}");

    v.retain(|&x| x != 30);
    println!("retain: {v:?}");

    w.sort();
    println!("sorted {w:?}, binary_search 5: {:?}", w.binary_search(&5));
    w.reverse();
    w.dedup();
    println!("reversed {w:?}, contains 3: {}", w.contains(&3));

    let tail = w.split_off(1);
    println!("split_off: {w:?} {tail:?}");
    w.clear();
    println!("empty: {}", w.is_empty());
}
