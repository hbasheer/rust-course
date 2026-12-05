enum Event {
    Click { x: i32, y: i32 },
    Key(char),
    Resize(u32, u32),
}

fn main() {
    let events = [Event::Click { x: 3, y: 4 }, Event::Key('q'), Event::Resize(800, 600)];
    for e in &events {
        match e {
            Event::Click { x, y: 0 } => println!("click on the top edge at x={x}"),
            Event::Click { x, .. } => println!("click at x={x}"), // .. ignores the rest
            Event::Key(c) => println!("key {c}"),
            Event::Resize(w, h) => println!("resize {w}x{h}"),
        }
    }

    let nums = [1, 2, 3, 4, 5];
    let [first, .., last] = nums; // always matches an array of known length
    println!("first {first}, last {last}");
    match &nums[..] {
        [] => println!("empty"),
        [one] => println!("one: {one}"),
        [head, rest @ ..] => println!("head {head}, {} more", rest.len()),
    }

    let ((a, b), c) = ((1, 2), 3);
    println!("{a} {b} {c}");
    println!("is key: {}", matches!(events[1], Event::Key(_)));
}
