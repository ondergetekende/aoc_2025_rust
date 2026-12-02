use crate::puzzle::PuzzleInput;

pub fn part1(_input: PuzzleInput) -> Option<String> {
    None
}

pub fn part2(_input: PuzzleInput) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), None, None)]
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

        assert_eq!(part1(input.clone()), None);
        assert_eq!(part2(input), None);
    }
}
