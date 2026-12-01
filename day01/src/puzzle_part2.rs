use crate::puzzle::PuzzleInput;

pub trait Part2 {
    fn part2(&self) -> String;
}

impl Part2 for PuzzleInput {
    fn part2(&self) -> String {
        let mut dial_position = 50;
        let mut zero_crossings = 0;

        for dial_movement in &self.moves {
            dial_position += dial_movement.net_move();

            zero_crossings += dial_position.div_euclid(100).abs();
            dial_position = dial_position.rem_euclid(100);
        }

        zero_crossings.to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "6")]
    #[case::example_input2("R1000", "10")]
    #[case::example_input3("L1000", "10")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part2(), expected);
    }

    #[test]
    #[ignore = "requires local day01/input.txt"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part2(), "6819");
    }
}
