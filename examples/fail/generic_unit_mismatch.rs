use std::marker::PhantomData;

struct Meters;
struct Feet;
struct Length<U> {
    value: f64,
    unit: PhantomData<U>,
}

fn add<U>(a: Length<U>, b: Length<U>) -> f64 {
    a.value + b.value
}

fn main() {
    let a: Length<Meters> = Length { value: 1.0, unit: PhantomData };
    let b: Length<Feet> = Length { value: 3.0, unit: PhantomData };
    println!("{}", add(a, b)); // error[E0308]: mismatched types, expected `Length<Meters>`, found `Length<Feet>`
}
