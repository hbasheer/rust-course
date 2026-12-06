use mockall::mock;
use mockall::predicate::eq;
use testing_demo::{Line, PriceSource, total};

mock! {
    pub Prices {} // generates MockPrices
    impl PriceSource for Prices {
        fn price(&self, sku: &str) -> Option<u32>;
    }
}

#[test]
fn asks_the_price_source_once_per_line() {
    let mut prices = MockPrices::new();
    prices.expect_price().with(eq("tea")).times(1).return_const(Some(450));
    prices.expect_price().with(eq("gone")).times(1).return_const(None);

    let lines = vec![Line { sku: "tea".into(), qty: 2 }, Line { sku: "gone".into(), qty: 9 }];
    assert_eq!(total(&lines, &prices), 900); // expectations are checked when the mock is dropped
}
