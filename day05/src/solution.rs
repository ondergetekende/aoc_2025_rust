use crate::puzzle::{Id, PuzzleInput};

fn build_range_lookup(
    mut ranges: Vec<std::ops::RangeInclusive<Id>>,
) -> Vec<std::ops::RangeInclusive<Id>> {
    let mut merged_ranges = Vec::<std::ops::RangeInclusive<Id>>::new();

    ranges.sort_by_key(|r| *r.start());

    for range in ranges.into_iter() {
        let end = *range.end();
        if let Some(last) = merged_ranges.last_mut()
            && *last.end() >= *range.start()
        {
            *last = *last.start()..=*last.end().max(&end);
            continue;
        }
        merged_ranges.push(range);
    }
    merged_ranges
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let merged_ranges = build_range_lookup(input.ranges);

    Some(
        input
            .ids
            .iter()
            .filter(|&id| {
                // Find the first range that ends after the provided id
                let partition_index = merged_ranges.partition_point(|range| range.end() < id);

                // Check if the id falls within the found range
                if let Some(rng) = merged_ranges.get(partition_index)
                    && rng.contains(id)
                {
                    true
                } else {
                    false
                }
            })
            .count()
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    Some(
        build_range_lookup(input.ranges)
            .iter()
            .map(|range| range.end() - range.start() + 1)
            .sum::<Id>()
            .to_string(),
    )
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
