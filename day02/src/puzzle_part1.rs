use crate::puzzle::PuzzleInput;

pub trait Part1 {
    fn part1(&self) -> String;
}

fn find_funny_numbers(range: &crate::puzzle::IdRange) -> Vec<u64> {
    dbg!("Initial range: {:?}", range);
    let mut start = range.start;
    let mut end = range.end;
    let mut magnitude_start = 1 + (range.start as f64).log10().floor() as u32;
    let mut magnitude_end = 1 + (range.end as f64).log10().floor() as u32;

    if !magnitude_start.is_multiple_of(2) {
        start = 10u64.pow(magnitude_start);
        magnitude_start += 1;
    }
    if !magnitude_end.is_multiple_of(2) {
        end = 10u64.pow(magnitude_end-1) - 1;
        magnitude_end -= 1;
    }
    assert!(
        magnitude_end <= magnitude_start,
        "Magnitude start should be greater than or equal to magnitude end, and both should be even"
    );

    let half_magnitude = magnitude_start / 2;
    let pow_hm = 10u64.pow(half_magnitude);

    let start_at = start / pow_hm;
    let stop_at = end / pow_hm;

    (start_at..=stop_at)
        .into_iter()
        .filter_map(|candidate| {
            let expanded_candidate = candidate * pow_hm + candidate;
            if expanded_candidate >= range.start && expanded_candidate <= range.end {
                Some(expanded_candidate)
            } else {
                None
            }
        })
        .collect::<Vec<u64>>()
}

impl Part1 for PuzzleInput {
    fn part1(&self) -> String {
        self.ranges.iter()
            .map(|range| find_funny_numbers(range).into_iter().sum::<u64>())
            .sum::<u64>()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::puzzle::IdRange;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "1227775554")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part1(), expected);
    }

    #[rstest]
    #[case::c1(11, 22, &[11,22])]
    #[case::c2(95, 115, &[99])]
    #[case::c3(998, 1012, &[1010])]
    #[case::c4(1188511880, 1188511890, &[1188511885])]
    #[case::c5(222220, 222224, &[222222])]
    #[case::c6(1698522, 1698528, &[])]
    #[case::c7(446443, 446449, &[446446])]
    #[case::c8(38593856, 38593862, &[38593859])]
    fn test_solve_additional(#[case] start: u64, #[case] end: u64, #[case] expected: &[u64]) {
        let input = IdRange { start, end };
        let funny_numbers = find_funny_numbers(&input);
        assert_eq!(funny_numbers, expected);
    }

    #[test]
    #[ignore = "requires local day02/input.txt"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part1(), "UNSOLVED");
    }
}
