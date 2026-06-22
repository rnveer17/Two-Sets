use std::time::Instant;
use std::hint::black_box;
use two_sets::{build_sets_greedy, build_sets_pattern};
use std::fs;

fn main() {
    // Read all test cases from tests/inout/
    let test_dir = "tests/inout";
    let mut test_cases = Vec::new();

    if let Ok(entries) = fs::read_dir(test_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("in") {
                let output_file = path.with_extension("out");
                if output_file.exists() {
                    test_cases.push(path);
                }
            }
        }
    }

    if test_cases.is_empty() {
        println!("No test cases found. Run `cargo build` first to download them.");
        return;
    }

    test_cases.sort_by_key(|p| {
        p.file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<u32>()
            .unwrap_or(0)
    });

    println!("{:>10} | {:>15} | {:>15} | {:>15}", 
             "n", "Greedy (ms)", "Pattern (ms)", "Diff (ms)");
    println!("{:-<10}-+-{:-<15}-+-{:-<15}-+-{:-<15}", "", "", "", "");

    for input_file in &test_cases {
        let content = fs::read_to_string(input_file).unwrap();
        let n: usize = content.trim().parse().unwrap_or(0);

        if n == 0 {
            continue;
        }

        let start = Instant::now();
        let _ = black_box(build_sets_greedy(n));
        let dur_greedy = start.elapsed();

        let start = Instant::now();
        let _ = black_box(build_sets_pattern(n));
        let dur_pattern = start.elapsed();

        let greedy_ms = dur_greedy.as_secs_f64() * 1000.0;
        let pattern_ms = dur_pattern.as_secs_f64() * 1000.0;
        let diff_ms = greedy_ms - pattern_ms;

        println!(
            "{:>10} | {:>15.2} | {:>15.2} | {:>15.2}",
            n, greedy_ms, pattern_ms, diff_ms
        );
    }
}