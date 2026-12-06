use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box; // stops the optimizer from deleting the work being measured
use testing_demo::{Line, PriceSource, total};

struct Flat;
impl PriceSource for Flat {
    fn price(&self, _sku: &str) -> Option<u32> {
        Some(100)
    }
}

fn bench_total(c: &mut Criterion) {
    let lines: Vec<Line> = (0..1000).map(|i| Line { sku: format!("sku{i}"), qty: 2 }).collect();
    c.bench_function("total of 1000 lines", |b| b.iter(|| total(black_box(&lines), &Flat)));
}

criterion_group!(benches, bench_total);
criterion_main!(benches);
