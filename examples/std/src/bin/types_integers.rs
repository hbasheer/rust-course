fn main() {
    let a: u8 = 255;
    let b = 1_000_000i64; // suffix sets the type
    let hex = 0xff;
    let bin = 0b1010;

    println!("{a} {b} {hex} {bin}");
    println!("u8 range: {}..={}", u8::MIN, u8::MAX);
    println!("i32 max: {}", i32::MAX);

    println!("checked: {:?}", a.checked_add(1)); // None on overflow
    println!("wrapping: {}", a.wrapping_add(1));
    println!("saturating: {}", a.saturating_add(1));
    println!("7 / 2 = {}, 7 % 2 = {}, -7 / 2 = {}", 7 / 2, 7 % 2, -7 / 2);
    println!("2^10 = {}", 2u32.pow(10));
}
