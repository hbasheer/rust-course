fn main() {
    let big: i32 = 300;
    println!("300 as u8 = {}", big as u8); // truncates, never panics
    println!("-1 as u32 = {}", -1i32 as u32);
    println!("3.99 as i32 = {}", 3.99f64 as i32); // truncates toward zero

    let safe: Result<u8, _> = u8::try_from(big); // checked conversion
    println!("try_from 300: {safe:?}");
    let widened: i64 = i64::from(big); // lossless, always works
    println!("from: {widened}");

    let parsed: i32 = "42".parse().unwrap();
    println!("parsed + 1 = {}", parsed + 1);
}
