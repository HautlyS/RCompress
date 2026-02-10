use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use image::ImageBuffer;
use std::fs;
use std::path::PathBuf;

fn setup_test_image(width: u32, height: u32) -> ImageBuffer<image::Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = (x % 256) as u8;
        let g = (y % 256) as u8;
        let b = ((x + y) % 256) as u8;
        *pixel = image::Rgba([r, g, b, 255]);
    }
    img
}

fn bench_image_loading(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_loading");

    for size in [256, 512, 1024, 2048].iter() {
        group.throughput(Throughput::Elements(*size as u64 * *size as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}x{}", size, size)),
            size,
            |b, &size| {
                b.iter(|| {
                    let _ = setup_test_image(size as u32, size as u32);
                });
            },
        );
    }
    group.finish();
}

fn bench_compression_settings(c: &mut Criterion) {
    let mut group = c.benchmark_group("compression_settings");

    for quality in [40, 60, 80, 95].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("quality_{}", quality)),
            quality,
            |b, &quality| {
                b.iter(|| {
                    let _settings = black_box(quality);
                });
            },
        );
    }
    group.finish();
}

fn bench_parallel_vs_sequential(c: &mut Criterion) {
    let mut group = c.benchmark_group("parallel_vs_sequential");
    group.sample_size(10);

    group.bench_function("sequential_simulation", |b| {
        b.iter(|| {
            for _i in 0..100 {
                let _ = black_box(i32::pow(2, 10));
            }
        });
    });

    group.bench_function("parallel_simulation", |b| {
        b.iter(|| {
            let _result = black_box((0..100).map(|i| i32::pow(2, 10)).sum::<i32>());
        });
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_image_loading,
    bench_compression_settings,
    bench_parallel_vs_sequential
);
criterion_main!(benches);
