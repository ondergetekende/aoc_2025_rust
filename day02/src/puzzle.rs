use std::str::FromStr;

use nom::{
    self, IResult, Parser,
    bytes::complete::tag,
    character::complete::{multispace0, u64},
    combinator::map,
    sequence::{delimited, pair, separated_pair},
};

#[derive(Debug, PartialEq, Clone)]
pub struct IdRange {
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, PartialEq, Clone)]
pub struct PuzzleInput {
    pub ranges: Vec<IdRange>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        for range in &self.ranges {
            if range.start > range.end {
                return Err(format!(
                    "Invalid range: start {} is greater than end {}",
                    range.start, range.end
                ));
            }
        }

        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let puzzle_parser = map(
            nom::multi::separated_list0(
                pair(tag(","), multispace0),
                separated_pair(u64, tag("-"), u64).map(|(start, end)| IdRange { start, end }),
            ),
            |ranges| PuzzleInput { ranges },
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
    #[case::trailing_input("TODO\nunexpected")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
