//! Microbenchmarks for [`myproject::factorial`].
//!
//! Run with:
//!     cargo bench
//! Or for a quick sanity check (~1 s):
//!     cargo bench-quick     # alias defined in .cargo/config.toml
//!
//! HTML reports land at `target/criterion/report/index.html`.

// `criterion_group!` expands to a public function the lints expect to see
// documented; benches aren't a published API, so allow missing-docs here.
#![allow(missing_docs)]

use criterion::{Criterion, black_box, criterion_group, criterion_main};

use myproject::factorial;

fn bench_factorial(c: &mut Criterion) {
    let mut group = c.benchmark_group("factorial");
    for &n in &[5i64, 10, 15, 20, 30] {
        group.bench_with_input(format!("n={n}"), &n, |b, &n| {
            b.iter(|| factorial(black_box(n)));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_factorial);
criterion_main!(benches);
