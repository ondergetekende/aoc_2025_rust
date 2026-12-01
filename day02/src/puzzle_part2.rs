use crate::puzzle::PuzzleInput;

pub trait Part2 {
    fn part2(&self) -> String;
}

fn find_funny_numbers(range: &crate::puzzle::IdRange) -> Vec<u64> {
    (range.start..=range.end)
        .into_iter()
        .filter(|&candidate| {
            let digit_count = 1 + (candidate as f64).log10().floor() as u32;

            for chunk_size in 1..=digit_count / 2 {
                if !digit_count.is_multiple_of(chunk_size) {
                    continue;
                }

                // find the last N digits
                let trail = candidate % 10u64.pow(chunk_size);

                let mut z = trail;
                for _ in 0..(digit_count / chunk_size - 1) {
                    z = z * 10u64.pow(chunk_size) + trail;
                }
                if z == candidate {
                    return true;
                }
            }
            false
        })
        .collect()
}

impl Part2 for PuzzleInput {
    fn part2(&self) -> String {
        self.ranges
            .iter()
            .map(|range| find_funny_numbers(range).into_iter().sum::<u64>())
            .sum::<u64>()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "4174379265")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part2(), expected);
    }

    #[rstest]
    #[case::c1(11, 22, &[11,22])]
    #[case::c2(95, 115, &[99, 111])]
    #[case::c3(998, 1012, &[999, 1010])]
    #[case::c4(1188511880, 1188511890, &[1188511885])]
    #[case::c5(222220, 222224, &[222222])]
    #[case::c6(1698522, 1698528, &[])]
    #[case::c7(446443, 446449, &[446446])]
    #[case::c8(38593856, 38593862, &[38593859])]
    #[case::c9(565653, 565659, &[565656])]
    #[case::c10(824824821, 824824827, &[824824824])]
    #[case::c11(2121212118, 2121212124, &[2121212121])]

    fn test_solve_additional(#[case] start: u64, #[case] end: u64, #[case] expected: &[u64]) {
        use crate::puzzle::IdRange;

        let input = IdRange { start, end };
        let funny_numbers = find_funny_numbers(&input);
        assert_eq!(funny_numbers, expected);
    }

    #[test]
    #[ignore = "requires local day02/input.txt"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part2(), "UNSOLVED");
    }
}
