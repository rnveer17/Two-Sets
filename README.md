# Two Sets – Two Algorithms in Rust

## Overview

Solves the Two Sets problem using two different approaches:
1. **Greedy** – assigns numbers from largest to smallest
2. **Pattern-based** – uses mathematical construction

The goal is to split numbers `1` to `n` into two sets with equal sum.

---

## Algorithms

### 1. Greedy (`build_sets_greedy`)

Works from largest to smallest. If adding the number doesn't exceed the target sum (`half`), add it to `group_a`. Otherwise, add to `group_b`.

**Time:** O(n) – one pass through the numbers  
**Space:** O(n) – stores both sets

### 2. Pattern-based (`build_sets_pattern`)

Uses the property that a solution exists only when `n % 4 == 0` or `n % 4 == 3`. Builds sets directly using a fixed pattern.

**Time:** O(n) – one pass through the numbers  
**Space:** O(n) – stores both sets

---

## Benchmark

The benchmark runs both algorithms on **all CSES test cases**. It reads each `.in` file from `tests/inout/`, measures execution time for both algorithms, and prints a comparison table.

```bash
cargo run --release --bin bench
```

**Results:**

| n | Greedy (ms) | Pattern (ms) | Diff (ms) |
|---|---|---|---|
| 5 | 0.00 | 0.00 | 0.00 |
| 260443 | 3.37 | 2.01 | 1.36 |
| 1000000 | 10.26 | 9.00 | 1.27 |

For small `n`, both algorithms are too fast to measure (0.00 ms). For `n = 260,443`, the pattern version is slightly faster. For `n = 1,000,000`, the pattern version is noticeably faster.

---

## Why Pattern is Sometimes Faster

### 1. Per-Element Decisions

The greedy version checks every number and decides which set it belongs to (`if running + num <= half`). The pattern version follows a fixed rule and constructs the sets directly with no per-element decisions.

### 2. Branching Overhead

The greedy version has a branch for every number, which can cause branch mispredictions on very large inputs. The pattern version has fewer branches and is more predictable for the CPU.

### 3. Writes to Memory

Both versions use `Vec`s, which store elements contiguously in memory. However, the pattern version places numbers in pairs, so it writes to memory less often. This gives it a small cache advantage for very large `n`.

**Conclusion:** Both algorithms are O(n) and perform similarly for most inputs. The pattern version is slightly faster for extremely large `n` because it avoids per-element decisions and does fewer writes. 

---

## How to Run

### Run the main program
```bash
echo "7" | cargo run
```

### Run the benchmark
```bash
cargo run --release --bin bench
```

### Run tests
```bash
cargo test
```

```