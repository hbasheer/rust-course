use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

// What #[derive(Debug)] writes for you:
impl fmt::Debug for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Point").field("x", &self.x).field("y", &self.y).finish()
    }
}

fn parse_with_question(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n = s.parse::<i32>()?;
    Ok(n * 2)
}

#[allow(clippy::useless_conversion)] // From::from written out on purpose, as ? does it
fn parse_without_question(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n = match s.parse::<i32>() {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)), // what ? expands to, roughly
    };
    Ok(n * 2)
}

#[allow(clippy::while_let_on_iterator)] // the for loop written out on purpose
fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{p:?} / {p:#?}");

    let v = vec![10, 20];
    for x in &v {
        print!("{x} ");
    }
    println!("(for loop)");
    let mut iter = IntoIterator::into_iter(&v); // what `for x in &v` expands to
    while let Some(x) = iter.next() {
        print!("{x} ");
    }
    println!("(desugared)");

    println!("{:?} {:?}", parse_with_question("21"), parse_without_question("21"));
    println!("{}", parse_with_question("x") == parse_without_question("x"));

    let name = "ana";
    let s1 = format!("hi {name}");
    let s2 = fmt::format(format_args!("hi {}", name)); // what format! builds on
    println!("{s1} == {s2}: {}", s1 == s2);

    let closure_sum = {
        let k = 3;
        move |n: i32| n + k // a closure is a struct holding k, with a call method
    };
    println!("closure: {}", closure_sum(4));
}
