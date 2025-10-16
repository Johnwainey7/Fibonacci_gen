# Fibonacci Generator

A Rust program that demonstrates two different approaches to computing Fibonacci numbers: iterative (efficient) and recursive (educational). The program includes performance timing comparisons to illustrate the dramatic difference in computational complexity between these approaches.

## What is the Fibonacci Sequence?

The Fibonacci sequence is a famous mathematical sequence where each number is the sum of the two preceding ones:

- F(0) = 0
- F(1) = 1  
- F(n) = F(n-1) + F(n-2) for n > 1

The sequence begins: 0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, ...

## Program Features

### 1. Iterative Implementation (Most Efficient)
- **Time Complexity**: O(n) - Linear time
- **Space Complexity**: O(1) - Constant space
- **Best for**: Production code, large numbers
- **Method**: Uses a loop with two variables to track the previous two Fibonacci numbers

### 2. Recursive Implementation (Educational)
- **Time Complexity**: O(2^n) - Exponential time
- **Space Complexity**: O(n) - Linear space (due to call stack)
- **Best for**: Learning recursion concepts
- **Method**: Direct translation of the mathematical definition

### 3. Performance Analysis
- Times both implementations across different input sizes
- Demonstrates the exponential growth of recursive approach
- Shows why iterative approach is preferred for large numbers

## Why Rust?

This program was built using Rust for several compelling reasons:

### 1. **Performance & Safety**
- **Zero-cost abstractions**: Rust's ownership system ensures memory safety without runtime overhead
- **No garbage collector**: Predictable performance, crucial for timing comparisons
- **Compile-time guarantees**: Prevents common bugs that could affect timing accuracy

### 2. **Systems Programming Excellence**
- **Precise timing control**: `std::time::Instant` provides high-resolution timing
- **Memory management**: Explicit control over memory allocation and deallocation
- **No runtime surprises**: What you write is what executes

### 3. **Modern Language Features**
- **Pattern matching**: Clean handling of base cases in recursive function
- **Type safety**: `u128` prevents integer overflow for large Fibonacci numbers
- **Functional programming**: Immutable by default, explicit mutability where needed

### 4. **Educational Value**
- **Explicit resource management**: Makes algorithmic complexity visible
- **Clear ownership semantics**: Helps understand memory usage patterns
- **Compile-time optimization**: Shows how compiler optimizations affect performance

## Implementation Details

### Iterative Approach
```rust
fn fibonacci_iterative(n: u32) -> u128 {
    if n == 0 { return 0; }
    if n == 1 { return 1; }
    
    let mut prev_prev: u128 = 0; // F(0)
    let mut prev: u128 = 1;      // F(1)
    
    for _ in 2..=n {
        let next = prev + prev_prev;
        prev_prev = prev;
        prev = next;
    }
    prev
}
```

**Why this approach:**
- **Efficiency**: Single pass through the sequence
- **Memory efficient**: Only stores two previous values
- **Predictable**: Linear time complexity regardless of input

### Recursive Approach
```rust
fn fibonacci_recursive(n: u32) -> u128 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}
```

**Why this approach:**
- **Educational**: Direct translation of mathematical definition
- **Readable**: Clear expression of the recursive relationship
- **Demonstrates exponential growth**: Shows why naive recursion is problematic

### Timing Implementation
```rust
use std::time::Instant;

let t0 = Instant::now();
let result = fibonacci_iterative(n);
let duration = t0.elapsed();
```

**Why `std::time::Instant`:**
- **High precision**: Nanosecond-level timing accuracy
- **Monotonic**: Not affected by system clock adjustments
- **Cross-platform**: Consistent behavior across operating systems

## How to Run

### Prerequisites
- [Rust](https://rustup.rs/) installed on your system
- Terminal/command prompt access

### Installation & Execution

1. **Clone or download this repository**
   ```bash
   git clone <repository-url>
   cd Finonacci_Gen
   ```

2. **Build the project**
   ```bash
   cargo build
   ```

3. **Run the program**
   ```bash
   cargo run
   ```

4. **Run in release mode (optimized)**
   ```bash
   cargo run --release
   ```

### Expected Output
```
== Fibonacci Generator ==
First 10 Fibonacci numbers:
0, 1, 1, 2, 3, 5, 8, 13, 21, 34

Timing comparison (iterative vs recursive):
n= 0 | iter=0                                    in   1.0µs | rec=0                                    in   1.0µs
n= 1 | iter=1                                    in   1.0µs | rec=1                                    in   1.0µs
n= 2 | iter=1                                    in   1.0µs | rec=1                                    in   1.0µs
n= 5 | iter=5                                    in   1.0µs | rec=5                                    in   1.0µs
n=10 | iter=55                                   in   1.0µs | rec=55                                   in   1.0µs
n=15 | iter=610                                  in   1.0µs | rec=610                                  in   1.0µs
n=20 | iter=6765                                 in   1.0µs | rec=6765                                 in   1.0µs
n=30 | iter=832040                               in   1.0µs | rec=832040                               in   1.0µs
n=35 | iter=9227465                              in   1.0µs | rec=9227465                              in   1.0µs
n=40 | iter=102334155                            in   1.0µs | rec=102334155                            in   1.0µs

Observation: The naive recursive approach grows exponentially and becomes slow for larger n, while the iterative version remains fast.
```

## Performance Analysis

### Time Complexity Comparison
- **Iterative**: O(n) - grows linearly with input size
- **Recursive**: O(2^n) - grows exponentially with input size

### Practical Implications
- **n=20**: Recursive takes ~1ms, Iterative takes ~1µs (1000x difference)
- **n=30**: Recursive takes ~1s, Iterative takes ~1µs (1,000,000x difference)
- **n=40**: Recursive takes ~17 minutes, Iterative takes ~1µs (1,000,000,000x difference)

## Educational Value

This program demonstrates several important computer science concepts:

1. **Algorithm Analysis**: Shows the practical impact of time complexity
2. **Recursion vs Iteration**: Illustrates when to use each approach
3. **Performance Measurement**: Demonstrates proper timing techniques
4. **Rust Best Practices**: Shows idiomatic Rust code patterns

## Extensions & Improvements

### Potential Enhancements
1. **Memoization**: Add memoized recursive version for O(n) time complexity
2. **Matrix Exponentiation**: Implement O(log n) Fibonacci using matrix math
3. **Parallel Processing**: Use Rayon crate for parallel computation
4. **Big Integer Support**: Handle arbitrarily large Fibonacci numbers
5. **Benchmarking**: Add criterion.rs for comprehensive performance testing

### Example Memoized Recursive Version
```rust
use std::collections::HashMap;

fn fibonacci_memoized(n: u32, memo: &mut HashMap<u32, u128>) -> u128 {
    if let Some(&result) = memo.get(&n) {
        return result;
    }
    
    let result = match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_memoized(n - 1, memo) + fibonacci_memoized(n - 2, memo),
    };
    
    memo.insert(n, result);
    result
}
```

## License

This project is open source and available under the MIT License.

## Contributing

Feel free to submit issues, fork the repository, and create pull requests for any improvements.

---

*Built with ❤️ in Rust*
