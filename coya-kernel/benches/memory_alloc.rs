//! Бенчмарки аллокатора памяти

use criterion::{criterion_group, criterion_main, Criterion};

fn bench_allocate_pages(c: &mut Criterion) {
    c.bench_function("allocate_1_page", |b| {
        b.iter(|| {
            // Бенчмарк выделения 1 страницы
        });
    });
    
    c.bench_function("allocate_100_pages", |b| {
        b.iter(|| {
            // Бенчмарк выделения 100 страниц
        });
    });
}

criterion_group!(benches, bench_allocate_pages);
criterion_main!(benches);