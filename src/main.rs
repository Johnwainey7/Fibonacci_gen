use std::time::Instant;

fn main() {
    println!("== Fibonacci Generator ==");

    // Demo: print first n Fibonacci numbers
    let n = 10;
    println!("First {} Fibonacci numbers:", n);
    print_fibonacci_sequence(n);

    // Compare iterative vs recursive for different inputs
    let test_ns: [u32; 10] = [0, 1, 2, 5, 10, 15, 20, 30, 35, 40];
    println!("\nTiming comparison (iterative vs recursive):");
    for &k in &test_ns {
        // Iterative timing
        let t0 = Instant::now();
        let fi = fibonacci_iterative(k);
        let dt_iter = t0.elapsed();

        // Recursive timing (skip very large k to keep runtime reasonable)
        let (fr_opt, dt_rec_opt) = if k <= 40 {
            let t1 = Instant::now();
            let fr = fibonacci_recursive(k);
            let dt = t1.elapsed();
            (Some(fr), Some(dt))
        } else {
            (None, None)
        };

        match (fr_opt, dt_rec_opt) {
            (Some(fr), Some(dt_rec)) => {
                println!(
                    "n={k:>2} | iter={fi:<39} in {:>8?} | rec={fr:<39} in {:>8?}",
                    dt_iter, dt_rec
                );
            }
            _ => {
                println!(
                    "n={k:>2} | iter={fi:<39} in {:>8?} | rec=SKIPPED (too slow)",
                    dt_iter
                );
            }
        }
    }

    println!(
        "\nObservation: The naive recursive approach grows exponentially and becomes slow for larger n, while the iterative version remains fast."
    );
}

fn print_fibonacci_sequence(n: u32) {
    if n == 0 {
        println!("(none)");
        return;
    }
    let mut values = Vec::with_capacity(n as usize);
    for i in 0..n {
        values.push(fibonacci_iterative(i));
    }
    let line = values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    println!("{}", line);
}

fn fibonacci_recursive(n: u32) -> u128 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

fn fibonacci_iterative(n: u32) -> u128 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }
    let mut prev_prev: u128 = 0; // F(0)
    let mut prev: u128 = 1;      // F(1)
    for _ in 2..=n {
        let next = prev + prev_prev;
        prev_prev = prev;
        prev = next;
    }
    prev
}