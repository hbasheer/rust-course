use std::marker::PhantomData;

struct Matrix<const R: usize, const C: usize> {
    cells: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn size(&self) -> (usize, usize) {
        (R, C)
    }
}

fn sum_array<const N: usize>(values: [i32; N]) -> i32 {
    values.iter().sum()
}

struct Meters;
struct Feet;

struct Length<Unit> {
    value: f64,
    unit: PhantomData<Unit>, // a type-level tag, zero bytes at run time
}

impl<U> Length<U> {
    fn new(value: f64) -> Self {
        Length { value, unit: PhantomData }
    }
    fn add(self, other: Length<U>) -> Length<U> {
        Length::new(self.value + other.value) // same unit only
    }
}

impl Length<Feet> {
    fn to_meters(&self) -> Length<Meters> {
        Length::new(self.value * 0.3048)
    }
}

fn main() {
    let m = Matrix { cells: [[1, 2, 3], [4, 5, 6]] };
    println!("matrix {:?}, first row {:?}", m.size(), m.cells[0]);
    println!("sum {}", sum_array([1, 2, 3, 4]));

    let total = Length::<Feet>::new(10.0).add(Length::new(5.0));
    let meters: Length<Meters> = total.to_meters();
    println!("{} ft = {:.2} m", total.value, meters.value);
    println!("size of Length: {} bytes", std::mem::size_of::<Length<Feet>>());
}
