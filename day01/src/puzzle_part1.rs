use crate::puzzle::PuzzleInput;

pub trait Part1 {
    fn part1(&self) -> String;
}

impl Part1 for PuzzleInput {
    fn part1(&self) -> String {
        let mut dial_position = 50;
        let mut zero_count = 0;

        for dial_movement in &self.moves {
            dial_position = (dial_position + dial_movement.net_move()).rem_euclid(100);
            if dial_position == 0 {
                zero_count += 1;
            }
        }

        zero_count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "3")]
    // #[case::example_input("L68", "82")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part1(), expected);
    }

    #[test]
    #[ignore = "requires local day01/input.txt"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part1(), "1154");
    }
}
