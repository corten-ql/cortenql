# A part of CortenQL

This package is a part of [CortenQL](https://crates.io/crates/cortenql), a GraphQL framework for services that many teams contribute to. **Services depend on `cortenql`, not on this package.** The `cortenql` crate gives access to everything here that a service may need.

It is a package of its own because it runs at another time, such as in the compiler, or because the boundary keeps the parts of the framework apart. All packages of CortenQL are released together with the same version, and each requires exactly that version of the others. Build scripts that write generated code to a file use `cortenql_codegen` directly, with the same version as `cortenql`.

The minimum Rust version is 1.89. There are no feature flags.

- [Documentation](https://cortenql.dev)
- [What each package does](https://github.com/corten-ql/cortenql/blob/main/docs/architecture.md)

CortenQL is a port of [Airbnb Viaduct](https://github.com/airbnb/viaduct) and has the Apache 2.0 license, like the original. It is not affiliated with or endorsed by Airbnb. `NOTICE` has the details.
