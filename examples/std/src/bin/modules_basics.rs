mod shop {
    pub mod cart {
        #[derive(Debug, Default)]
        pub struct Cart {
            pub items: Vec<String>,
            total_cents: u64, // private: only code in this module can touch it
        }

        impl Cart {
            pub fn add(&mut self, item: &str, cents: u64) {
                self.items.push(item.to_string());
                self.total_cents += cents;
                super::log("added"); // super: the parent module
            }
            pub fn total(&self) -> String {
                crate::format_money(self.total_cents) // crate: the root of this crate
            }
        }
    }

    pub(crate) fn log(event: &str) {
        // visible anywhere in this crate, not outside it
        println!("[shop] {event}");
    }

    fn secret() -> u8 {
        7
    }

    pub fn lucky() -> u8 {
        secret()
    }
}

fn format_money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

use shop::cart::Cart; // bring a path into scope
use std::collections::{BTreeMap, HashMap as Map}; // groups and renames

fn main() {
    let mut cart = Cart::default();
    cart.add("tea", 450);
    cart.add("cup", 1299);
    println!("{:?} {}", cart.items, cart.total());
    println!("lucky {}", shop::lucky());

    let mut a: Map<&str, i32> = Map::new();
    a.insert("x", 1);
    let b: BTreeMap<_, _> = a.into_iter().collect();
    println!("{b:?}");
}
