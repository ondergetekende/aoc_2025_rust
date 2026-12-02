use std::{ops::RangeInclusive, str::FromStr};

use nom::{
    self, IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, multispace0, multispace1},
    combinator::map,
    multi::{self, separated_list1},
    sequence::{delimited, separated_pair},
};

pub type Id = i64;

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub ranges: Vec<RangeInclusive<Id>>,
    pub ids: Vec<Id>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.ranges.is_empty() {
            return Err("No ranges provided".to_string());
        }
        for range in &self.ranges {
            if range.is_empty() {
                return Err(format!("Empty range: {:?}", range));
            }
        }
        if self.ids.is_empty() {
            return Err("No ids provided".to_string());
        }
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let puzzle_parser = map(
            separated_pair(
                multi::separated_list1(
                    multispace1,
                    separated_pair(complete::i64, tag("-"), complete::i64)
                        .map(|(start, end)| start..=end),
                ),
                tag("\n\n"),
                separated_list1(multispace1, complete::i64),
            ),
            |(ranges, ids)| PuzzleInput { ranges, ids },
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
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = input.parse::<PuzzleInput>().unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::not_valid("Not valid input")]
    #[case::trailing_input("TODO\nunexpected")]
    #[case::empty("")]
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        assert!(input.parse::<PuzzleInput>().is_err());
    }
}
