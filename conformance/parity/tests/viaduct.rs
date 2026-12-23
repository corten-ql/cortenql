//! Compares CortenQL with what Viaduct answered to the same requests.
//!
//! `golden/` has the recorded answers. With `PARITY_ANSWERS`, another file is compared.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs};

use cortenql_parity::compare::{compare, Verdict};
use cortenql_parity::App;
use serde_json::Value;

fn recorded() -> Vec<PathBuf> {
    let files = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/golden")).expect("the folder can be read");
    files.map(|file| file.expect("the folder can be read").path()).collect()
}

#[tokio::test]
async fn cortenql_answers_like_viaduct() {
    let files = env::var("PARITY_ANSWERS").map_or_else(|_| recorded(), |path| vec![path.into()]);
    let lines: String = files.iter().map(|path| fs::read_to_string(path).expect("the file can be read")).collect();
    let app = App::new().await.expect("the app can be built");
    let (mut same, mut known, mut different) = (0, BTreeMap::<_, u32>::new(), Vec::new());
    for line in lines.lines() {
        let line: Value = serde_json::from_str(line).expect("a line is JSON");
        let answer = app.answer(&line).await.expect("the request can be sent");
        match compare(&line["answer"], &answer) {
            Verdict::Same => same += 1,
            Verdict::Known(reason) => *known.entry(reason).or_default() += 1,
            Verdict::Different(what) => {
                let request =
                    [&line["name"], &line["viewer"], &line["schema"], &line["runs_again"], &line["variables"]];
                let query = line["query"].as_str().unwrap_or_default();
                different.push(format!("{request:?}\n{query}\n  {what}\n"));
            }
        }
    }
    println!("{same} answers are the same. Known differences: {known:#?}");
    assert!(same > 0, "there are no answers to compare");
    let shown = different.iter().take(20).cloned().collect::<Vec<_>>().join("\n");
    assert!(different.is_empty(), "{} answers are different:\n\n{shown}", different.len());
}
