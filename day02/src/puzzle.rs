use std::path::PathBuf;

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
    pub fn validate_assumptions(&self) -> Result<(), String> {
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

/// Reads the named input file relative to this day's crate root.
///
/// The input is read at run time, and not embedded with `include_str!`, so this
/// crate compiles and its example-based tests run before the unpublished puzzle
/// input exists.
pub fn read_input(file_name: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file_name))
}
