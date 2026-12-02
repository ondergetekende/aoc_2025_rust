use {{project-name}}::{puzzle::PuzzleInput, solution};

fn main() {
    for (name, puzzle) in PuzzleInput::iterate_parsed_inputs() {
        match puzzle {
            Ok(puzzle) => {
                let solution_part1 = solution::part1(puzzle.clone());
                let solution_part2 = solution::part2(puzzle);

                println!(
                    "{name:<20}{s1:<20}{s2:<20}",
                    s1 = solution_part1.as_deref().unwrap_or("<no solution>"),
                    s2 = solution_part2.as_deref().unwrap_or("<no solution>"),
                );
            }
            Err(e) => {
                println!("{name:<20}<parse error> {e}");
            }
        }
    }
}
