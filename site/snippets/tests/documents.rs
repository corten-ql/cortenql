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
    let library = include_str!("../getting-started/greetings.rs");
    let app = include_str!("../getting-started/main.rs");
    // The steps 3 to 5. Step 6 shows parts of a service with several modules, as `src/tenants.rs` has it.
    let steps = document.split("## 6.").next().unwrap();
    let code = blocks(steps, "rust");
    assert_eq!(3, code.len());
    for (block, program) in code.into_iter().zip([library, library, app]) {
        assert!(program.contains(block), "not in getting-started/:\n{block}");
    }
    assert_eq!(vec![include_str!("../schema/greetings.graphqls")], blocks(steps, "graphql"));

    let output = Command::new(env!("CARGO_BIN_EXE_getting_started")).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().contains("Hello, World!"));
}
