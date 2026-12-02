use crate::puzzle::{Joltage, PuzzleInput};

/// Computes the best combined joltage for a given input slice and length.
///
/// # Arguments
/// * `input` - A slice of `Joltage` values representing the available batteries.
/// * `length` - The number of batteries to combine.
///
/// # Returns
/// The best combined joltage as a `u64`.
fn best_combined_joltage(input: &[Joltage], length: usize) -> u64 {
    // Trivial case: if length is 1, return the maximum joltage.
    if length == 1 {
        return *input.iter().max().unwrap() as u64;
    }

    // Find the possible candidates for the leading battery.
    let candidates = &input[0..=input.len() - length];
    let (first_idx, first_joltage) = candidates
        .iter()
        .enumerate()
        .rev() // When equal prioritize earlier candidates, as max_by_key will pick the last one otherwise
        .max_by_key(|(_idx, joltage)| *joltage)
        .unwrap();

    // Find the best joltage for the remaining slice
    let second_joltage = best_combined_joltage(&input[first_idx + 1..], length - 1);

    // Combine the first battery's joltage with the best of the remaining slice.
    (*first_joltage as u64) * 10u64.pow(length as u32 - 1) + second_joltage
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .banks
            .iter()
            .map(|bank| best_combined_joltage(&bank.batteries, 2))
            .sum::<u64>()
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .banks
            .iter()
            .map(|bank| best_combined_joltage(&bank.batteries, 12))
            .sum::<u64>()
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), Some("357"), Some("3121910778619"))]
    fn test_solve(
        #[case] input: &str,
        #[case] expected_part1: Option<&str>,
        #[case] expected_part2: Option<&str>,
    ) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input.clone()).as_deref(), expected_part1);
        assert_eq!(part2(input).as_deref(), expected_part2);
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");

        assert_eq!(part1(input.clone()), Some("17324".to_string()));
        assert_eq!(part2(input), Some("171846613143331".to_string()));
    }
}
