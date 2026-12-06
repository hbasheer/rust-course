//! A tiny shopping cart, used to show tests, doc tests and docs.

/// Where prices come from: a database, an API, or a mock in tests.
pub trait PriceSource {
    fn price(&self, sku: &str) -> Option<u32>;
}

/// A line in the cart.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub sku: String,
    pub qty: u32,
}

/// Adds up the cart in cents, skipping unknown products.
///
/// # Examples
///
/// ```
/// use testing_demo::{total, Line, PriceSource};
///
/// struct Fixed;
/// impl PriceSource for Fixed {
///     fn price(&self, _sku: &str) -> Option<u32> { Some(100) }
/// }
///
/// let lines = vec![Line { sku: "tea".into(), qty: 3 }];
/// assert_eq!(total(&lines, &Fixed), 300);
/// ```
pub fn total(lines: &[Line], prices: &impl PriceSource) -> u32 {
    lines.iter().filter_map(|l| prices.price(&l.sku).map(|p| p * l.qty)).sum()
}

/// Applies a percentage discount, rounding down.
///
/// ```
/// assert_eq!(testing_demo::discount(1000, 15), 850);
/// ```
///
/// # Panics
///
/// Panics if `percent` is over 100.
pub fn discount(cents: u32, percent: u32) -> u32 {
    assert!(percent <= 100, "discount over 100%: {percent}");
    cents - cents * percent / 100
}

#[cfg(test)]
mod tests {
    use super::*; // unit tests can see private items too

    struct Menu;
    impl PriceSource for Menu {
        fn price(&self, sku: &str) -> Option<u32> {
            match sku {
                "tea" => Some(450),
                "cup" => Some(1299),
                _ => None,
            }
        }
    }

    #[test]
    fn totals_known_products() {
        let lines = vec![Line { sku: "tea".into(), qty: 2 }, Line { sku: "cup".into(), qty: 1 }];
        assert_eq!(total(&lines, &Menu), 2199);
    }

    #[test]
    fn skips_unknown_products() {
        let lines = vec![Line { sku: "???".into(), qty: 5 }];
        assert_eq!(total(&lines, &Menu), 0, "unknown products should cost nothing");
    }

    #[test]
    #[should_panic(expected = "over 100%")]
    fn rejects_huge_discounts() {
        discount(100, 150);
    }

    #[test]
    fn can_return_result() -> Result<(), String> {
        let d = discount(200, 50);
        if d == 100 { Ok(()) } else { Err(format!("got {d}")) }
    }
}
