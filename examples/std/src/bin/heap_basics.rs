use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Job {
    priority: u8, // compared first, because it is the first field
    name: &'static str,
}

fn main() {
    let mut heap = BinaryHeap::from([3, 1, 4, 1, 5]); // a max-heap
    heap.push(9);
    println!("peek {:?}", heap.peek());
    let mut out = Vec::new();
    while let Some(x) = heap.pop() {
        out.push(x);
    }
    println!("largest first: {out:?}");

    let mut min_heap = BinaryHeap::new();
    for x in [3, 1, 4] {
        min_heap.push(Reverse(x)); // Reverse flips the order
    }
    println!("smallest: {:?}", min_heap.pop().map(|Reverse(x)| x));

    let mut jobs = BinaryHeap::new();
    jobs.push(Job { priority: 1, name: "backup" });
    jobs.push(Job { priority: 5, name: "deploy" });
    jobs.push(Job { priority: 3, name: "email" });
    while let Some(job) = jobs.pop() {
        println!("{} ({})", job.name, job.priority);
    }

    let top3: Vec<i32> = BinaryHeap::from(vec![7, 2, 9, 4, 8]).into_sorted_vec().into_iter().rev().take(3).collect();
    println!("top 3: {top3:?}");
}
