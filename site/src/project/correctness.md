# How correctness is checked

An engine for GraphQL has many features that each look simple and that interact: fragments, nulls that move up, lists, batches, variables, errors. Bugs sit in the combinations, where nobody thinks of writing a test. So CortenQL does not only have tests that a person wrote.

## Three kinds of evidence

**The tests of upstream.** Viaduct's own tests were ported together with the code they test. They say what the authors of the engine had in mind.

**Generated requests.** A generator makes a small world: a schema, objects, resolvers with a certain behaviour, and a request with variables. The engine answers the request, and so does an *oracle*, a second and much simpler executor that was written from the GraphQL specification. The oracle shares no code with the engine, so the two do not share their mistakes. If data, errors or the calls of resolvers differ, the case is made as small as possible and kept, and from then on every run tries it again.

**Answers of the original.** The Kotlin engine was asked 400 requests, 147 of them invalid. Its answers are stored, and CortenQL has to give the same ones, with the same messages in the same places.

## Who tests the tests

A suite that finds nothing could be good news, or it could be blind. Two checks tell which:

- *Canaries* are patches that each add one plausible bug to the engine. Every one of them must be noticed by a test.
- *Mutation testing* changes the code in small ways, such as `<` into `<=`, and counts how many changes the tests notice.

The numbers, as [the README of the suite](repo:conformance/suite/README.md) has them. GitHub Actions is turned off for the repository at the moment, so the nightly run is started by hand.

{{#document conformance/suite/README.md#Coverage}}

{{#document conformance/suite/README.md#Every night}}

## What is known to be wrong

Findings that are not fixed are listed in [`known.toml`](repo:conformance/suite/findings/known.toml), each with a description next to it and a case that shows it. Tests fail for every difference that is not on this list, and also report when an entry is no longer true.

What the suite does not cover is at [the end of its README](repo:conformance/suite/README.md). [The design of the test system](../internals/test-system.md) has the details and the reasons.
