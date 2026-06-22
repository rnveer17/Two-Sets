use two_sets::build_sets_pattern;

fn main() {
    // Read n from stdin
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let n: usize = input.trim().parse().expect("Please enter a valid number");

    let result = build_sets_pattern(n);

    match result {
        Some((group_a, group_b)) => {
            println!("YES");
            println!("{}", group_a.len());
            for num in &group_a {
                print!("{} ", num);
            }
            println!();
            println!("{}", group_b.len());
            for num in &group_b {
                print!("{} ", num);
            }
            println!();
        }
        None => {
            println!("NO");
        }
    }
}