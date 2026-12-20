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
    // The steps 1 to 5. Step 6 shows parts of a service with several modules, as `src/tenants.rs` has it.
    let steps = document.split("## 6.").next().unwrap();
    let code = blocks(steps, "rust");
    assert_eq!(4, code.len());
    for block in code {
        assert!(app.contains(block), "not in getting-started/main.rs:\n{block}");
    }
    assert_eq!(vec![include_str!("../schema/greetings.graphqls")], blocks(steps, "graphql"));

    let output = Command::new(env!("CARGO_BIN_EXE_getting_started")).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(printed.contains("Hello, World!") && printed.contains("Hello, Ferris!"), "{printed}");
}
