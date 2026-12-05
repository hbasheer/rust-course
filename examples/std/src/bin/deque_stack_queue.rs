use std::collections::{LinkedList, VecDeque};

fn main() {
    let mut stack = Vec::new(); // a Vec is the stack
    stack.push(1);
    stack.push(2);
    stack.push(3);
    println!("peek {:?}", stack.last());
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!("(last in, first out)");

    let mut queue = VecDeque::new(); // a ring buffer: cheap at both ends
    queue.push_back("a");
    queue.push_back("b");
    queue.push_front("first");
    println!("{queue:?} front {:?} back {:?}", queue.front(), queue.back());
    while let Some(item) = queue.pop_front() {
        print!("{item} ");
    }
    println!("(first in, first out)");

    let mut window: VecDeque<i32> = VecDeque::with_capacity(3);
    for n in 1..=5 {
        if window.len() == 3 {
            window.pop_front();
        }
        window.push_back(n);
    }
    println!("last three: {window:?}");
    window.rotate_left(1);
    println!("rotated: {window:?}, index 0 = {}", window[0]);

    let mut list = LinkedList::new(); // rarely the right choice
    list.push_back(2);
    list.push_front(1);
    let mut more = LinkedList::from([3, 4]);
    list.append(&mut more); // O(1) splice
    println!("{list:?}");
}
