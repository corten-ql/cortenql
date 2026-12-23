//! `docs/getting-started.md` shows the program in `getting-started/`. It is read on GitHub too, so it has the
//! code itself and does not include it.
use std::process::Command;

/// The code blocks of this language.
fn blocks<'a>(document: &'a str, language: &str) -> Vec<&'a str> {
    let start = format!("```{language}\n");
    document.split(&start).skip(1).map(|rest| rest.split("```").next().unwrap()).collect()
}

#[test]
fn the_code_of_getting_started_is_the_program_that_runs() {
    let document = include_str!("../../../docs/getting-started.md");
    // Without the lines that mark a part of the file for the first page of the site.
    let app: String = include_str!("../getting-started/main.rs")
        .lines()
        .filter(|line| !line.starts_with("// ANCHOR"))
        .flat_map(|line| [line, "\n"])
        .collect();
    let code = blocks(document, "rust");
    assert_eq!(1, code.len());
    for block in code {
        assert!(app.contains(block), "not in getting-started/main.rs:\n{block}");
    }
    assert_eq!(vec![include_str!("../schema/greetings.graphqls")], blocks(document, "graphql"));

    let output = Command::new(env!("CARGO_BIN_EXE_getting_started")).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(document.contains(&printed), "{printed}");
}
