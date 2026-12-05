fn main() {
    let mut v = Vec::with_capacity(4); // room for 4 without reallocating
    println!("len {} cap {}", v.len(), v.capacity());
    for i in 0..4 {
        v.push(i);
    }
    println!("len {} cap {}", v.len(), v.capacity());
    v.push(4); // grows: allocates a bigger buffer and moves the elements
    println!("len {} cap >= 5: {}", v.len(), v.capacity() >= 5);

    v.clear(); // drops the elements, keeps the buffer
    println!("after clear: len {} cap >= 5: {}", v.len(), v.capacity() >= 5);
    v.shrink_to_fit();
    println!("after shrink: cap {}", v.capacity());

    let mut people = vec![("bo", 25), ("ana", 31), ("cy", 25)];
    people.sort_by_key(|&(_, age)| age); // stable: equal keys keep their order
    println!("{people:?}");
    people.sort_by(|a, b| a.0.cmp(b.0));
    println!("{people:?}");

    let grid = vec![vec![0; 3]; 2]; // 2 rows of 3
    println!("{grid:?}");
    let drained: Vec<_> = people.drain(..2).collect();
    println!("drained {drained:?}, left {people:?}");
}
