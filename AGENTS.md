# Rules for agents

They apply to every change in this repository. [CONTRIBUTING.md](CONTRIBUTING.md) has the checks to run and says where things go. The person who reviews reads every pull request, and does not usually write Rust.

## Pull requests

- **At most 400 changed lines**, added and removed together. The `Cargo.lock` files and generated files (`crates/codegen/testdata/*.rs`) do not count. Check before you open it:

  ```sh
  git diff --shortstat origin/main... -- . ':!*Cargo.lock' ':!crates/codegen/testdata/*.rs'
  ```

  For a pull request on top of another one, compare with the branch of that one.
- **One piece of work each.** If work can be separated, separate it. Changes of the framework (`crates/`) and changes of the examples (`examples/`) are never in one pull request. Say what the parts are and in which order to read them before you open the first one.
- **Side by side where possible.** Parts that do not need each other, such as two examples, start from the same branch, so that they can be merged in any order. Only stack a part on another one if it needs it.
- **Each part is useful alone.** After each merge, everything builds, the tests pass and the documents are true.
- If a change does not fit into 400 lines, ask before you open it.

## Commits

- A reviewer reads a pull request commit by commit. Each commit is one step that has a reason of its own.
- Each commit builds and passes the tests of what it touches.
- Moving or renaming code is a commit of its own, without a change of behaviour.
- The message says what the step does and why. No commits like "fix", "format" or "review comments": put those changes into the commit they belong to before you open the pull request.

## The overview of a pull request

Write it in plain words, in this order:

1. **What gets better**, for somebody who uses CortenQL, with the code before and after if it changes.
2. **The parts**, if there are several, with links and this one marked.
3. **Commit by commit**, one line for each, in the order to read them.
4. **How Rust works here.** Explain each construct that has no direct counterpart in languages like Kotlin or Java, such as macros, ownership, lifetimes, traits or crates, where this change depends on it. Say what it does here and why it is needed. Leave the section out if there is none.
5. **What to look at**: trade-offs, changes of behaviour and what was not tested.
