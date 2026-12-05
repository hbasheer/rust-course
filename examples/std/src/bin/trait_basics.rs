trait Describe {
    fn name(&self) -> String; // required: every implementer writes it

    fn describe(&self) -> String {
        // provided: a default that implementers may override
        format!("This is {}", self.name())
    }
}

struct Dog;
struct Robot {
    model: u32,
}

impl Describe for Dog {
    fn name(&self) -> String {
        "a dog".to_string()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        format!("robot #{}", self.model)
    }
    fn describe(&self) -> String {
        format!("Beep. I am {}", self.name())
    }
}

trait Double {
    fn double(&self) -> Self;
}

impl Double for i32 {
    // you can implement your trait for types you did not write
    fn double(&self) -> Self {
        self * 2
    }
}

fn main() {
    println!("{}", Dog.describe());
    println!("{}", Robot { model: 7 }.describe());
    println!("{}", 21.double());
}
