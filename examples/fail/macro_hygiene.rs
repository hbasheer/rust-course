macro_rules! make_x {
    () => {
        let x = 1; // this x belongs to the macro, not to the caller
    };
}

fn main() {
    make_x!();
    println!("{x}"); // error[E0425]: cannot find value `x` in this scope
}
