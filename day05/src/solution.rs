use crate::puzzle::{Id, PuzzleInput};

fn build_range_lookup(
    ranges: &mut [std::ops::RangeInclusive<i64>],
) -> Vec<std::ops::RangeInclusive<i64>> {
    let mut merged_ranges = Vec::<std::ops::RangeInclusive<i64>>::new();

    ranges.sort_by_key(|r| *r.start());

    for range in ranges {
        let end = *range.end();
        if let Some(last) = merged_ranges.last_mut()
            && *last.end() >= *range.start()
        {
            *last = *last.start()..=*last.end().max(&end);
            continue;
        }
        merged_ranges.push(range.clone());
    }
    merged_ranges
}

pub fn part1(mut input: PuzzleInput) -> Option<String> {
    let merged_ranges = build_range_lookup(&mut input.ranges);

    input
        .ids
        .iter()
        .filter(|id| {
            merged_ranges
                .binary_search_by(|range| {
                    if *id < range.start() {
                        std::cmp::Ordering::Greater
                    } else if *id > range.end() {
                        std::cmp::Ordering::Less
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .is_ok()
        })
        .count()
        .to_string()
        .into()
}

pub fn part2(mut input: PuzzleInput) -> Option<String> {
    build_range_lookup(&mut input.ranges)
        .iter()
        .map(|range| range.end() - range.start() + 1)
        .sum::<Id>()
        .to_string()
        .into()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), Some("3"), Some("14"))]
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

        assert_eq!(part1(input.clone()), Some("617".to_string()));
        assert_eq!(part2(input), Some("338258295736104".to_string()));
    }
}
