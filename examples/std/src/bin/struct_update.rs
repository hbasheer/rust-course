#[derive(Debug)]
struct Rect {
    w: u32,
    h: u32,
}

impl Rect {
    fn square(size: u32) -> Self {
        Self { w: size, h: size }
    }
    fn area(&self) -> u32 {
        self.w * self.h
    }
    fn can_hold(&self, other: &Rect) -> bool {
        self.w > other.w && self.h > other.h
    }
    fn scale(&mut self, k: u32) {
        self.w *= k;
        self.h *= k;
    }
}

fn main() {
    let mut r = Rect { w: 3, h: 4 };
    let s = Rect::square(2);
    println!("area {} holds square: {}", r.area(), r.can_hold(&s));
    r.scale(2);
    let Rect { w, h } = r; // destructure fields into variables
    println!("scaled to {w}x{h}");
}
