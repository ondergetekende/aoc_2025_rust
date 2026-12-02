use std::str::FromStr;

use nom::{
    self, IResult, Parser, character::complete::multispace0, combinator::map, sequence::delimited,
};

#[derive(Debug, PartialEq, Clone)]
pub enum DialMove {
    Left { clicks: i32 },
    Right { clicks: i32 },
}

impl DialMove {
    pub fn net_move(&self) -> i32 {
        match self {
            DialMove::Left { clicks } => -*clicks,
            DialMove::Right { clicks } => *clicks,
        }
    }
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct PuzzleInput {
    pub moves: Vec<DialMove>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let puzzle_parser = map(
            nom::multi::separated_list1(
                multispace0,
                nom::branch::alt((
                    map(
                        nom::sequence::preceded(
                            nom::character::complete::char('L'),
                            nom::character::complete::i32,
                        ),
                        |clicks| DialMove::Left { clicks },
                    ),
                    map(
                        nom::sequence::preceded(
                            nom::character::complete::char('R'),
                            nom::character::complete::i32,
                        ),
                        |clicks| DialMove::Right { clicks },
                    ),
                )),
            ),
            |moves| PuzzleInput { moves },
        );
        let mut tolerant_parser = delimited(multispace0, puzzle_parser, multispace0);

        let parsed: IResult<&str, PuzzleInput> = tolerant_parser.parse_complete(text);
        match parsed {
            Ok((remaining, result)) => {
                if !remaining.is_empty() {
                    return Err(format!("Unexpected remaining input: {remaining}"));
                }
                result.validate_assumptions()?;
                Ok(result)
            }
            Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
                Err(format!("Parse error: {e:?}"))
            }
            Err(nom::Err::Incomplete(_)) => Err("Parse error: Incomplete input".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"))]
    /// Verifies that the example input is valid.
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = input.parse::<PuzzleInput>().unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::not_valid("Not valid input")]
    #[case::invalid_line("1\nbar\n2")]
    #[case::empty("")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
