# 013: The resolver and the checker of a field share the names of their variables

Oracle: none, the engine did not start. Found by `checkers` in `tests/cortenql.rs`.

## Case

The resolver and the checker of a field both have required selections with a variable `r1`. The one of the checker comes from a field. The start fails with an `InvalidVariableException`, because the use of `r1` in the selections of the resolver is checked against the variable of the checker. It also fails if both select the path that the variable comes from.

| | |
| --- | --- |
| Expected | Both belong to different authors, and neither knows the other. The variables of each are its own, as they are when the selections are executed. |
| Actual | The service does not start. |

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/FromFieldVariablesHaveValidPaths.kt`, `validate`: it puts the variables of all required selections of a coordinate into one map. By reading, upstream behaves the same; this was not run on the JVM.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/tenant_loading/variable_validators.rs`.

## Effect on generation

The variables of checkers get names of their own.
