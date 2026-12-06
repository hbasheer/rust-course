---
title: Mocking and property tests
section: tooling
order: 20
roadmap: [Mocking & Property Based Testing]
summary: Mocks for traits with mockall, and generated test cases with proptest. mockall 0.15, proptest 1.12.
---

To test code that depends on a database or an API, depend on a trait instead of a concrete type, then hand the code a fake in tests. **mockall** generates mock implementations of traits, with expectations on arguments and call counts. **proptest** generates hundreds of random inputs for a property that must always hold, and when one fails it shrinks it to the smallest failing case.

## Cheat sheet

| You want to | Write |
|---|---|
| Mock a trait in your own crate | `#[cfg_attr(test, mockall::automock)] trait PriceSource { .. }`, then `MockPriceSource::new()` |
| Mock from an integration test | `mock! { pub Prices {} impl PriceSource for Prices { fn price(&self, sku: &str) -> Option<u32>; } }` |
| Expect a call | `m.expect_price().with(eq("tea")).times(1).return_const(Some(450))` |
| Compute the reply | `.returning(\|sku\| Some(sku.len() as u32))` |
| Any argument | `.withf(\|sku\| sku.starts_with("t"))` |
| Calls in order | `let mut seq = Sequence::new();` with `.in_sequence(&mut seq)` |
| A property test | `proptest! { #[test] fn name(x in 0u32..100) { prop_assert!(..) } }` |
| Strategies | `any::<u32>()`, `0..100`, `"[a-z]{1,8}"` (regex), `prop::collection::vec(s, 0..20)` |
| Your own type | `#[derive(Arbitrary)]` from `proptest-derive`, or `prop_compose!` |
| More or fewer cases | `ProptestConfig::with_cases(1000)` |
| A hand-written fake | a small struct implementing the trait, often simpler than a mock |

## A mock with expectations

{{example testing_mock}}

## Property tests

{{example testing_props}}

All of these run in the `cargo test` output shown on the [testing](#/testing) page.

## Coming from Ruby or JavaScript

- mockall is RSpec's `instance_double` and `expect(..).to receive`, or `jest.fn()` with `toHaveBeenCalledWith`, but only for traits: Rust has no monkey patching, so code must take a trait (or generic) to be mockable.
- proptest is the Rust version of Hypothesis or fast-check.

## Common errors

**"No matching expectation found".** The mock was called with arguments no expectation accepts. Check the `with(..)` predicates.

**"Expectation called fewer than 1 times" when the test ends.** A `times(n)` expectation was not met; mocks verify on drop.

**A property test fails with a tiny input.** That is the shrunk counterexample, the smallest input that breaks the property. proptest saves it in `proptest-regressions/` so it is retried on every run; commit that folder.

## Under the hood

mockall's macros generate a struct with one expectation list per method and an implementation of the trait that searches the list on each call. proptest's strategies produce random values together with a way to make them simpler, which is how it shrinks a failing case step by step.

## Links

- [mockall](https://docs.rs/mockall/0.15.0/mockall/) and [proptest book](https://proptest-rs.github.io/proptest/)
