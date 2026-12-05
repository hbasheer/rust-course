use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    name: String,
    children: RefCell<Vec<Rc<Node>>>, // shared children we can add to later
    parent: RefCell<Weak<Node>>, // a weak link avoids a reference cycle
}

fn main() {
    let shared = Rc::new(String::from("config"));
    let a = Rc::clone(&shared); // cheap: bumps a counter, no deep copy
    let b = shared.clone();
    println!("count {}, all see {a} {b}", Rc::strong_count(&shared));
    drop(a);
    println!("after drop: {}", Rc::strong_count(&shared));

    let log = RefCell::new(Vec::new()); // mutate through a shared reference
    log.borrow_mut().push("start");
    log.borrow_mut().push("stop");
    println!("log {:?}, len {}", log.borrow(), log.borrow().len());

    let hits = Cell::new(0); // Cell: for Copy values, no borrowing at all
    hits.set(hits.get() + 1);
    println!("hits {}", hits.get());

    let root = Rc::new(Node { name: "root".into(), children: RefCell::new(vec![]), parent: RefCell::new(Weak::new()) });
    let leaf = Rc::new(Node { name: "leaf".into(), children: RefCell::new(vec![]), parent: RefCell::new(Weak::new()) });
    *leaf.parent.borrow_mut() = Rc::downgrade(&root);
    root.children.borrow_mut().push(Rc::clone(&leaf));

    let parent_name = leaf.parent.borrow().upgrade().map(|p| p.name.clone());
    println!("leaf's parent: {parent_name:?}, root has {} child", root.children.borrow().len());
    println!("strong {} weak {}", Rc::strong_count(&root), Rc::weak_count(&root));

    let attempt = log.try_borrow_mut();
    println!("try_borrow_mut while free: {}", attempt.is_ok());
}
