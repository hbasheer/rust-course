use std::any::type_name;
use std::fmt::Display;

fn describe<T: Display>(value: T) -> String {
    // monomorphized: the compiler makes one copy of this function per T
    format!("{} is a {}", value, type_name::<T>())
}

trait Speak {
    fn speak(&self) -> String;
}
struct Dog;
struct Cat;
impl Speak for Dog {
    fn speak(&self) -> String {
        "woof".into()
    }
}
impl Speak for Cat {
    fn speak(&self) -> String {
        "meow".into()
    }
}

fn speak_static<T: Speak>(animal: &T) -> String {
    animal.speak() // resolved at compile time, can be inlined
}

fn speak_dynamic(animal: &dyn Speak) -> String {
    animal.speak() // looked up in the vtable at run time
}

fn main() {
    println!("{}", describe(42));
    println!("{}", describe(2.5));
    println!("{}", describe("text"));

    println!("{} {}", speak_static(&Dog), speak_static(&Cat));
    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    println!("{:?}", zoo.iter().map(|a| speak_dynamic(a.as_ref())).collect::<Vec<_>>());

    println!("&Dog: {} bytes, &dyn Speak: {} bytes (data pointer + vtable pointer)", size_of::<&Dog>(), size_of::<&dyn Speak>());
    let f: fn(i32) -> String = |n| format!("fn pointer got {n}");
    println!("{} ({} bytes)", f(7), size_of::<fn(i32) -> String>());
}
