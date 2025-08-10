use criterion::{Bencher, Criterion, Throughput, black_box, criterion_group, criterion_main};
use lipsum::{lipsum, lipsum_with_rng};
use masonry::core::BrushIndex;
use masonry::parley;
use parley::{FontWeight, StyleProperty};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use render::parley::FontStyle;

fn generate_text(n: usize, rng: &mut StdRng) -> String {
    let text = lipsum_with_rng(rng, n);
    text
}

fn generate_random_style(rng: &mut impl Rng) -> StyleProperty<'_, BrushIndex> {
    // Randomly pick which type of style property to generate.
    match rng.gen_range(0..4) {
        // Case 0: Generate a random font size
        0 => StyleProperty::FontSize(rng.gen_range(12.0..=36.0)),

        // Case 1: Pick a random font weight
        1 => {
            let weights = [
                FontWeight::THIN,
                FontWeight::NORMAL,
                FontWeight::BOLD,
                FontWeight::BLACK,
            ];
            let weight = weights[rng.gen_range(0..weights.len())];
            StyleProperty::FontWeight(weight)
        }

        // Case 2: Pick a random font style
        2 => {
            let styles = [FontStyle::Normal, FontStyle::Italic];
            let style = styles[rng.gen_range(0..styles.len())];
            StyleProperty::FontStyle(style)
        }

        // Case 3 (default): Generate a random RGBA color
        _ => StyleProperty::Brush(BrushIndex(rng.gen_range(0..30))),
    }
}

fn benchmark_random_styled_layout(b: &mut Bencher, text: &str) {
    // --- Setup (not benchmarked) ---
    // Use a seeded RNG for reproducible benchmarks.
    let mut rng = StdRng::seed_from_u64(42);
    let text_len = text.chars().count();

    // Setup font and layout contexts.
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::new();

    // Load multiple fonts (e.g., regular and bold)
    // Define some styles to choose from randomly.
    let styles = generate_random_style(&mut rng);

    // --- Benchmark Loop ---
    b.iter(|| {
        // Create a layout builder for Parley.
        let mut builder = layout_context.ranged_builder(&mut font_context, text, 1.0, true);

        // This is the core logic: apply random styles to random text chunks.
        let mut current_pos = 0;
        while current_pos < text_len {
            // Apply a random style from our predefined list.

            // Determine a random length for this chunk of text.
            let chunk_len = rng.gen_range(5..25).min(text_len - current_pos);
            let end_pos = current_pos + chunk_len;

            let style = generate_random_style(&mut rng);
            // Push the text chunk to the builder.
            // Using a slice is efficient as it avoids new allocations.
            builder.push(style, current_pos..end_pos);

            current_pos = end_pos;
        }

        // Build the layout object.
        let mut layout = builder.build(text);

        // **This is the main operation we are measuring.**
        // Perform line breaking and glyph positioning with a fixed width.
        layout.break_all_lines(None);

        // `criterion::black_box` prevents the compiler from optimizing away the result.
        criterion::black_box(layout);
    });
}

/// Sets up and runs the criterion benchmarks.
fn criterion_benchmark(c: &mut Criterion) {
    // Generate a larger block of text once to use for all benchmarks.
    // Using a larger text and slicing it is more efficient for setup.
    let mut rng = StdRng::seed_from_u64(101);

    // Create a benchmark group to organize the results.
    let mut group = c.benchmark_group("ParleyRandomStyleLayout");

    // Define several text lengths to test against.
    // This shows how performance scales with input size.
    for size in [256, 1024, 4096, 8192].iter() {
        // Set the throughput to bytes to get "KB/s" or "MB/s" in the report.
        let text = generate_text(*size, &mut rng);
        group.throughput(Throughput::Bytes(text.len() as u64));

        // Get a slice of the pre-generated text.

        // Define the benchmark for this specific input size.
        group.bench_with_input(
            format!("{} bytes", size), // The name for this specific test run
            &text,                     // The input data
            |b, text| benchmark_random_styled_layout(b, text), // The benchmark function
        );
    }
    group.finish();
}

// Register the benchmark group with Criterion's main runner.
criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
