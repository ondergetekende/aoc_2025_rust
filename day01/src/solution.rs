use crate::puzzle::PuzzleInput;

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut dial_position = 50;
    let mut zero_count = 0;

    for dial_movement in &input.moves {
        dial_position = (dial_position + dial_movement.net_move()).rem_euclid(100);
        if dial_position == 0 {
            zero_count += 1;
        }
    }

    Some(zero_count.to_string())
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let mut dial_position = 50;
    let mut zero_crossings = 0;

    for dial_movement in &input.moves {
        dial_position += dial_movement.net_move();

        zero_crossings += dial_position.div_euclid(100).abs();
        dial_position = dial_position.rem_euclid(100);
    }

    Some(zero_crossings.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "3")]
    // #[case::example_input("L68", "82")]
    fn test_solve_part1(#[case] input: &str, #[case] expected: &str) {
        let input = input.parse::<PuzzleInput>().unwrap();
        assert_eq!(part1(input).as_deref(), Some(expected));
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "6")]
    #[case::example_input2("R1000", "10")]
    #[case::example_input3("L1000", "10")]
    fn test_solve_part2(#[case] input: &str, #[case] expected: &str) {
        let input = input.parse::<PuzzleInput>().unwrap();
        assert_eq!(part2(input).as_deref(), Some(expected));
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input_part1() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");
        assert_eq!(part1(input).as_deref(), Some("1154"));
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input_part2() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");
        assert_eq!(part2(input).as_deref(), Some("6819"));
    }
}
