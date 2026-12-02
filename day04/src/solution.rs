use std::vec;

use aoc_grid::{Coordinate, Direction, Grid};

use crate::puzzle::{FloorTile, PuzzleInput};

fn is_accessible(floor: &Grid<FloorTile>, coordinate: Coordinate) -> bool {
    Direction::CARDINAL_8
        .iter()
        .copied()
        .filter(|&dir| floor.get(coordinate + dir) == Some(&FloorTile::Paper))
        .count()
        < 4
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .floor
            .iter_with_coordinates()
            .filter(|&(coord, floor)| {
                floor == &FloorTile::Paper && is_accessible(&input.floor, coord)
            })
            .count()
            .to_string(),
    )
}

pub fn part2(mut input: PuzzleInput) -> Option<String> {
    let mut removed = 0;
    loop {
        let previous_removed = removed;

        // Collect all coordinates of floor tiles that can be eliminated this round.
        let eliminatable = input
            .floor
            .iter_with_coordinates()
            .filter_map(|(coord, floor)| {
                if floor == &FloorTile::Paper && is_accessible(&input.floor, coord) {
                    Some(coord)
                } else {
                    None
                }
            })
            .collect::<vec::Vec<Coordinate>>();

        eliminatable.into_iter().for_each(|coord| {
            input.floor[coord] = FloorTile::Empty;
            removed += 1;
        });
        if removed == previous_removed {
            break;
        }
    }
    Some(removed.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), Some("13"), Some("43"))]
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

        assert_eq!(part1(input.clone()), Some("1351".to_string()));
        assert_eq!(part2(input), Some("8345".to_string()));
    }
}
