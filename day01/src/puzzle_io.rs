use crate::puzzle::PuzzleInput;

impl PuzzleInput {
    pub fn read_input(file: &str) -> Result<Self, std::io::Error> {
        let input_file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("inputs")
            .join(file);
        std::fs::read_to_string(input_file)?
            .parse()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn iterate_raw_inputs() -> impl Iterator<Item = (String, String)> {
        let input_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("inputs");
        let mut inputs = std::fs::read_dir(&input_dir)
            .inspect_err(|e| eprintln!("Cannot read {}: {e}", input_dir.display()))
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let entry = entry
                    .inspect_err(|e| eprintln!("Cannot read entry in {}: {e}", input_dir.display()))
                    .ok()?;
                let path = entry.path();
                if path.is_dir() {
                    return None;
                }
                let content = std::fs::read_to_string(&path)
                    .inspect_err(|e| eprintln!("Skipping {}: {e}", path.display()))
                    .ok()?;
                Some((entry.file_name().to_string_lossy().into_owned(), content))
            })
            .collect::<Vec<_>>();

        inputs.sort_by(|(a, _), (b, _)| a.cmp(b));
        inputs.into_iter()
    }

    pub fn iterate_parsed_inputs() -> impl Iterator<Item = (String, Result<Self, String>)> {
        Self::iterate_raw_inputs().map(|(name, content)| (name, content.parse()))
    }
}
