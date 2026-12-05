fn main() {
    let mut s = String::from("x");
    let a = &mut s;
    let b = &mut s; // error[E0499]: cannot borrow `s` as mutable more than once at a time
    a.push('1');
    b.push('2');
}
