use std::str::FromStr;

pub type Joltage = u8;

#[derive(Debug, Clone)]
pub struct Bank {
    pub batteries: Vec<Joltage>,
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub banks: Vec<Bank>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.banks.is_empty() {
            return Err("No banks found".to_string());
        }

        if let Some(joltage) = self
            .banks
            .iter()
            .flat_map(|c| c.batteries.iter())
            .find(|&joltage| *joltage == 0 || *joltage >= 10)
        {
            return Err(format!("Invalid joltage found: {}", joltage));
        }

        if let Some((idx, _bank)) = self
            .banks
            .iter()
            .enumerate()
            .find(|(_idx, bank)| bank.batteries.is_empty())
        {
            return Err(format!("Invalid bank found at index: {}", idx));
        }
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let result = text
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| c.to_digit(10).ok_or("Invalid digit").map(|d| d as Joltage))
                    .collect::<Result<Vec<_>, _>>()
                    .map(|batteries| Bank { batteries })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|banks| PuzzleInput { banks })
            .map_err(|e| e.to_string())?;
        result.validate_assumptions()?;
        Ok(result)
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
