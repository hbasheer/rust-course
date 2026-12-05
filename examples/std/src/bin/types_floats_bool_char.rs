fn main() {
    let x = 2.0; // f64 by default
    let y: f32 = 0.1;
    println!("{} {}", x / 3.0, y);
    println!("0.1 + 0.2 == 0.3: {}", 0.1 + 0.2 == 0.3);
    println!("close enough: {}", ((0.1f64 + 0.2) - 0.3).abs() < f64::EPSILON);
    println!("sqrt {:.3}, round {}, floor {}", 2f64.sqrt(), 2.5f64.round(), 2.7f64.floor());
    let nan = f64::NAN;
    println!("nan.is_nan(): {}, nan compared to itself: {:?}", nan.is_nan(), nan.partial_cmp(&nan));

    let ok = true;
    println!("!ok = {}, ok && false = {}", !ok, ok && false);

    let c = 'ج'; // a char is one Unicode scalar value, 4 bytes
    println!("{c} is alphabetic: {}, as u32: {}", c.is_alphabetic(), c as u32);
    println!("'7' to digit: {:?}", '7'.to_digit(10));
}
