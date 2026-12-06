use proptest::prelude::*;
use testing_demo::discount;

proptest! {
    #[test]
    fn discount_never_increases_the_price(cents in 0u32..1_000_000, percent in 0u32..=100) {
        prop_assert!(discount(cents, percent) <= cents);
    }

    #[test]
    fn zero_percent_changes_nothing(cents in any::<u32>()) {
        prop_assert_eq!(discount(cents, 0), cents);
    }
}
