
// ============================================================
// Approach 1: Greedy (Constructive)
// ============================================================
// Works from largest to smallest. If adding the number doesn't
// exceed the target sum, add it to group_a. Otherwise, add to group_b.
//
// Time complexity: O(n) | Space complexity: O(n)
// ============================================================
pub fn build_sets_greedy(n: usize) -> Option<(Vec<usize>, Vec<usize>)> {
    let total = n * (n + 1) / 2;

    if total % 2 != 0 {
        return None;
    }

    let half = total / 2;
    let mut group_a = Vec::new();
    let mut group_b = Vec::new();
    let mut running = 0;

    for num in (1..=n).rev() {
        if running + num <= half {
            group_a.push(num);
            running += num;
        } else {
            group_b.push(num);
        }
    }

    Some((group_a, group_b))
}

// ============================================================
// Approach 2: Pattern-based (Mathematical)
// ============================================================
// Uses the property that a solution exists only when:
// n % 4 == 0 or n % 4 == 3.
// Builds sets directly using a fixed pattern.
//
// Time complexity: O(n) | Space complexity: O(n)
// ============================================================
pub fn build_sets_pattern(n: usize) -> Option<(Vec<usize>, Vec<usize>)> {
    let total = n * (n + 1) / 2;

    if total % 2 != 0 {
        return None;
    }

    let mut group_a = Vec::new();
    let mut group_b = Vec::new();

    match n % 4 {
        0 => {
            // n = 4k
            let mut low = 1;
            let mut high = n;

            while low < high {
                group_a.push(low);
                group_a.push(high);
                group_b.push(low + 1);
                group_b.push(high - 1);
                low += 2;
                high -= 2;
            }
        }
        3 => {
            // n = 4k + 3
            group_a.push(1);
            group_a.push(2);
            group_b.push(3);

            let mut low = 4;
            let mut high = n;

            while low < high {
                group_a.push(low);
                group_a.push(high);
                group_b.push(low + 1);
                group_b.push(high - 1);
                low += 2;
                high -= 2;
            }
        }
        1 | 2 => {
            // n % 4 == 1 or 2 → impossible
            return None;
        }
        _ => unreachable!(),
    }

    Some((group_a, group_b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greedy_works_for_7() {
        let result = build_sets_greedy(7).unwrap();
        let (group_a, group_b) = result;
        assert_eq!(group_a.iter().sum::<usize>(), group_b.iter().sum::<usize>());
        assert_eq!(group_a.len() + group_b.len(), 7);
    }

    #[test]
    fn pattern_works_for_7() {
        let result = build_sets_pattern(7).unwrap();
        let (group_a, group_b) = result;
        assert_eq!(group_a.iter().sum::<usize>(), group_b.iter().sum::<usize>());
        assert_eq!(group_a.len() + group_b.len(), 7);
    }

    #[test]
    fn no_solution_for_2() {
        assert!(build_sets_pattern(2).is_none());
    }

    #[test]
    fn no_solution_for_5() {
        assert!(build_sets_pattern(5).is_none());
    }

    #[test]
    fn no_solution_for_6() {
        assert!(build_sets_pattern(6).is_none());
    }

    #[test]
    fn both_algorithms_give_same_result() {
        for n in 1..=20 {
            let greedy = build_sets_greedy(n);
            let pattern = build_sets_pattern(n);

            match (greedy, pattern) {
                (Some((g1, g2)), Some((p1, p2))) => {
                    assert_eq!(g1.iter().sum::<usize>(), g2.iter().sum::<usize>());
                    assert_eq!(p1.iter().sum::<usize>(), p2.iter().sum::<usize>());
                    assert_eq!(g1.iter().sum::<usize>(), p1.iter().sum::<usize>());
                    assert_eq!(g1.len() + g2.len(), n);
                    assert_eq!(p1.len() + p2.len(), n);
                }
                (None, None) => {}
                _ => panic!("Algorithms disagree for n={}", n),
            }
        }
    }
}