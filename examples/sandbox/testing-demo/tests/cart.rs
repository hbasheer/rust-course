// An integration test: a separate crate that only sees the public API.
use testing_demo::{Line, PriceSource, discount, total};

struct Flat(u32);

impl PriceSource for Flat {
    fn price(&self, _sku: &str) -> Option<u32> {
        Some(self.0)
    }
}

#[test]
fn discount_after_total() {
    let lines = vec![Line { sku: "a".into(), qty: 4 }];
    assert_eq!(discount(total(&lines, &Flat(250)), 10), 900);
}

#[test]
#[ignore = "slow: run with cargo test -- --ignored"]
fn huge_cart() {
    let lines: Vec<Line> = (0..1_000_000).map(|i| Line { sku: i.to_string(), qty: 1 }).collect();
    assert_eq!(total(&lines, &Flat(1)), 1_000_000);
}
