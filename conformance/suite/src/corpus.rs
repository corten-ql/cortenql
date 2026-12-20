//! The stored cases, and the findings that some of them are known to show.
//!
//! - `corpus/*.json` has cases that failed once. Every run replays them first.
//! - `findings/known.toml` lists the findings that are not fixed, with their cases. A listed case must still fail,
//!   so that a fix is noticed. Any other case must pass.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use cortenql_conformance_model::case::Case;
use cortenql_conformance_model::gen::EXCLUDABLE;
use serde::Deserialize;

use crate::property::verdict;

/// The content of `findings/known.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    /// The findings that are not fixed.
    #[serde(default)]
    pub finding: Vec<Finding>,
}
/// A confirmed difference between the engine and an oracle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The name of the Markdown file without extension, such as `001-title`.
    pub id: String,
    /// One line about it.
    pub title: String,
    /// The names of the files in `corpus/` that show it.
    #[serde(default)]
    pub cases: Vec<String>,
    /// What shows it in a test without cases. The test says what the lines mean.
    #[serde(default)]
    pub examples: Vec<String>,
    /// The features that generators leave out because of it. See `GenConfig::excluded`.
    #[serde(default)]
    pub excludes: Vec<String>,
}
impl Known {
    /// Reads the file and checks that everything it names exists.
    pub fn load() -> Self {
        let path = directory("findings").join("known.toml");
        let known: Self = toml::from_str(&read(&path)).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        for finding in &known.finding {
            assert!(directory("findings").join(format!("{}.md", finding.id)).exists(), "{} has no file", finding.id);
            assert!(!finding.cases.is_empty() || !finding.examples.is_empty(), "{} has no case", finding.id);
            for case in &finding.cases {
                assert!(directory("corpus").join(case).exists(), "{}: there is no {case}", finding.id);
            }
            for feature in &finding.excludes {
                assert!(EXCLUDABLE.contains(&feature.as_str()), "{}: cannot exclude {feature}", finding.id);
            }
        }
        known
    }
    /// Compares what fails in a test without cases with the examples that begin with the prefix. Panics if anything
    /// else fails, and if an example does not fail any more.
    pub fn compare(&self, prefix: &str, failures: &[(String, String)]) {
        let examples = self.finding.iter().flat_map(|finding| &finding.examples);
        let known: BTreeSet<_> = examples.filter_map(|example| example.strip_prefix(prefix)).collect();
        let is_new = |(example, _): &&(String, String)| !known.contains(example.as_str());
        let new: Vec<_> = failures.iter().filter(is_new).map(|(example, why)| format!("{example}: {why}")).collect();
        assert!(new.is_empty(), "{}", new.join("\n"));
        let fails = |known: &&&str| failures.iter().any(|(example, _)| example == **known);
        let gone: Vec<_> = known.iter().filter(|known| !fails(known)).collect();
        assert!(gone.is_empty(), "remove from findings/known.toml what does not fail any more: {gone:?}");
    }
    /// Everything that generators leave out.
    pub fn excluded(&self) -> BTreeSet<String> {
        self.finding.iter().flat_map(|finding| finding.excludes.iter().cloned()).collect()
    }
}

/// A directory of this crate.
pub fn directory(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}
fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
/// Reads a case from a file.
pub fn load(path: &Path) -> Case {
    Case::from_json(&read(path)).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Runs all stored cases. Prints the findings that are still there, and lists what is not as expected.
pub fn replay() -> Result<(), String> {
    let known = Known::load();
    let entries = fs::read_dir(directory("corpus")).map_err(|error| format!("corpus: {error}"))?;
    let mut paths: Vec<_> = entries.map(|entry| entry.expect("the corpus can be read").path()).collect();
    paths.retain(|path| path.extension().is_some_and(|extension| extension == "json"));
    paths.sort();
    let mut problems = Vec::new();
    for path in &paths {
        let name = path.file_name().expect("it is a file").to_string_lossy();
        let finding = known.finding.iter().find(|finding| finding.cases.iter().any(|case| *case == name));
        match (verdict(&load(path)), finding) {
            (Ok(_), None) => {}
            (Err(_), Some(finding)) => println!("known finding {}: {} ({name})", finding.id, finding.title),
            (Ok(_), Some(finding)) => {
                problems.push(format!("{name} passes. Remove it from {} in findings/known.toml", finding.id));
            }
            (Err(problem), None) => problems.push(format!("{name} fails: {problem}")),
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// Stores a case that failed and gives the path of its file.
pub fn save(property: &str, case: &Case) -> PathBuf {
    let text = case.to_json();
    // FNV-1a. The name only has to be stable and unlikely to be taken.
    let hash = text
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    let path = directory("corpus").join(format!("{property}-{:08x}.json", hash as u32));
    fs::write(&path, text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    path
}
