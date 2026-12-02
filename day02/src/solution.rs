use crate::puzzle::{IdRange, PuzzleInput};

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .ranges
            .iter()
            .flat_map(find_funny_numbers_part1)
            .sum::<u64>()
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .ranges
            .iter()
            .flat_map(find_funny_numbers_part2)
            .sum::<u64>()
            .to_string(),
    )
}

fn find_funny_numbers_part1(range: &IdRange) -> impl Iterator<Item = u64> {
    let mut start = range.start;
    let mut end = range.end;
    let mut magnitude_start = 1 + (range.start).ilog10();
    let mut magnitude_end = 1 + (range.end).ilog10();

    if !magnitude_start.is_multiple_of(2) {
        start = 10u64.pow(magnitude_start);
        magnitude_start += 1;
    }
    if !magnitude_end.is_multiple_of(2) {
        end = 10u64.pow(magnitude_end - 1) - 1;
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

    (start_at..=stop_at).filter_map(move |candidate| {
        let expanded_candidate = candidate * pow_hm + candidate;
        if expanded_candidate >= range.start && expanded_candidate <= range.end {
            Some(expanded_candidate)
        } else {
            None
        }
    })
}

fn find_funny_numbers_part2(range: &IdRange) -> impl Iterator<Item = u64> {
    (range.start..=range.end).into_iter().filter(|&candidate| {
        let digit_count = 1 + (candidate).ilog10();

        for chunk_size in 1..=digit_count / 2 {
            if !digit_count.is_multiple_of(chunk_size) {
                continue;
            }

            // find the last N digits
            let trail = candidate % 10u64.pow(chunk_size);
            let base = 10u64.pow(chunk_size);
            let repeat_count = digit_count / chunk_size;

            let repeated = (1..repeat_count).fold(trail, |partial, _| partial * base + trail);
            if repeated == candidate {
                return true;
            }
        }
        false
    })
}

#[cfg(test)]
mod tests {

    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "1227775554")]
    fn test_solve_part1(#[case] input: &str, #[case] expected: &str) {
        let input = input.parse::<PuzzleInput>().unwrap();
        assert_eq!(part1(input).as_deref(), Some(expected));
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "4174379265")]
    fn test_solve_part2(#[case] input: &str, #[case] expected: &str) {
        let input = input.parse::<PuzzleInput>().unwrap();
        assert_eq!(part2(input).as_deref(), Some(expected));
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
    fn test_solve_additional_part1(#[case] start: u64, #[case] end: u64, #[case] expected: &[u64]) {
        let input = IdRange { start, end };
        let funny_numbers = find_funny_numbers_part1(&input).collect::<Vec<u64>>();
        assert_eq!(funny_numbers, expected);
    }

    #[rstest]
    #[case::c1(11, 22, &[11,22])]
    // #[case::c2(95, 115, &[99, 111])]
    // #[case::c3(998, 1012, &[999, 1010])]
    // #[case::c4(1188511880, 1188511890, &[1188511885])]
    // #[case::c5(222220, 222224, &[222222])]
    // #[case::c6(1698522, 1698528, &[])]
    // #[case::c7(446443, 446449, &[446446])]
    // #[case::c8(38593856, 38593862, &[38593859])]
    // #[case::c9(565653, 565659, &[565656])]
    // #[case::c10(824824821, 824824827, &[824824824])]
    // #[case::c11(2121212118, 2121212124, &[2121212121])]
    fn test_solve_additional_part2(#[case] start: u64, #[case] end: u64, #[case] expected: &[u64]) {
        let input = IdRange { start, end };
        let funny_numbers = find_funny_numbers_part2(&input).collect::<Vec<u64>>();
        assert_eq!(funny_numbers, expected);
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input_part1() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");
        assert_eq!(part1(input).as_deref(), Some("UNSOLVED"));
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input_part2() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");
        assert_eq!(part2(input).as_deref(), Some("UNSOLVED"));
    }
}
