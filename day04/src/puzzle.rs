use aoc_grid::Grid;

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloorTile {
    Empty,
    Paper,
}

impl TryFrom<char> for FloorTile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(FloorTile::Empty),
            '@' => Ok(FloorTile::Paper),
            _ => Err(format!("Invalid floor tile character: {value}")),
        }
    }
}

impl From<FloorTile> for char {
    fn from(value: FloorTile) -> Self {
        match value {
            FloorTile::Empty => '.',
            FloorTile::Paper => '@',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub floor: Grid<FloorTile>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.floor.width() == 0 || self.floor.height() == 0 {
            return Err("Floor cannot be empty".to_string());
        }
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let floor = Grid::from_str(text)
            .map_err(|err| format!("Failed to parse floor: {err:#?}"))?
            .map(FloorTile::try_from);

        if let Some(err) = floor.iter().find_map(|cell| cell.clone().err()) {
            return Err(format!("Failed to parse floor: {err}"));
        }

        let puzzle = PuzzleInput {
            floor: floor.map(|cell| cell.unwrap()),
        };
        puzzle.validate_assumptions()?;
        Ok(puzzle)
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
