macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        // repetition: match one or more remaining expressions
        let rest = max_of!($($rest),+);
        if $x > rest { $x } else { rest }
    }};
}

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = std::collections::BTreeMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

macro_rules! getter {
    ($name:ident, $field:ident, $ty:ty) => {
        fn $name(&self) -> &$ty {
            &self.$field
        }
    };
}

struct User {
    email: String,
}

impl User {
    getter!(email, email, String); // generates a method
}

fn main() {
    println!("{}", square!(7));
    println!("{}", square!(2 + 1)); // $x:expr keeps the grouping: 9, not 5
    println!("{}", max_of!(3, 9, 4, 1));
    let ages = hashmap! { "ana" => 31, "bo" => 25, };
    println!("{ages:?}");
    println!("{}", User { email: "a@x.io".into() }.email());
}
