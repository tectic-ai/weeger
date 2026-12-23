<h1>
  <picture>
    <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/tectic-ai/weeger/main/docs/media/weeger-compact.svg">
    <img alt="weeger: Human corrections become lessons a human approves. Part of the tectic suite." width="100%" src="docs/media/weeger-social.svg">
  </picture>
</h1>

weeger is a Rust library that records what people change in an agent's work, proposes a lesson when the same failure repeats, and applies it only after a person approves.

One of three parts of the **tectic suite**: [takeln](https://github.com/tectic-ai/takeln) runs + [Reede](https://github.com/tectic-ai/reede) proves + **weeger learns**.

<img align="right" width="420" src="docs/media/quickstart.svg" alt="Terminal replay: three edits become one lesson, checked by replay and approved by a person">

## Quick start

You need [Rust 1.89 or newer](https://rustup.rs). No API key, no database.

**1. Get the code.**

```sh
git clone https://github.com/tectic-ai/weeger
cd weeger
```

**2. Watch corrections become a lesson.** A reviewer fixes the same wrong sentence in three refund replies. Expect `OK: three edits became one approved lesson.`

```sh
cargo run --example feedback
```

**3. See the whole suite on one reply.** takeln pauses the run, Reede signs the receipt, and weeger ties the edit to it.

```sh
cargo run --example suite
```

To use it in your own project, run `cargo add weeger`.

The agent in both examples is a hard-coded stand-in. They show the mechanism, not a measured improvement in a real model.

## One suite, three parts

| Part | Its job | What you get |
|---|---|---|
| [takeln](https://github.com/tectic-ai/takeln) | **Runs** the agent | durable steps, crash recovery, approval gates, budgets |
| [Reede](https://github.com/tectic-ai/reede) | **Governs** it and **proves** what it did | spending limits, allowed hosts, expiring credentials, signed receipts |
| **weeger** (this repository) | **Learns** from the people who correct it | edits as evidence, proposed lessons, replay checks, human approval |

A run goes through them in that order: takeln pauses it for a person, Reede refuses it or signs a receipt for it, and weeger ties the person's correction to that same receipt. [One runnable example](https://github.com/tectic-ai/weeger/blob/main/examples/suite.rs) shows all three on a single reply.

Use one part or all of them. takeln and Reede do not depend on each other. weeger is the feedback part of the Reede crate under its own name, so installing weeger installs Reede. All three are Rust and Apache-2.0. The names are Plattdeutsch, because the suite is built in Hamburg.

## How the loop works

| Step | What happens | Module |
|---|---|---|
| Capture | each section a person edited becomes one signal; an untouched draft becomes none | `correction`, `signal` |
| Judge | signals become judgements that name the exact evidence behind them | `reducer` |
| Propose | repeated failures produce one proposed lesson | `consumer` |
| Check | corrected drafts are replayed with and without the lesson | `golden` |
| Approve | applying a lesson is refused until a named person approves it | `consumer` |

## Where the code lives

The implementation is in the [reede](https://crates.io/crates/reede) crate, so a signal and the receipt of the run it judges share one identity. This crate re-exports those modules and adds no behaviour: `weeger::signal::Signal` is `reede::signal::Signal`. Report feedback bugs here or in Reede; both reach the same people.

## Status

weeger 0.1.0 is on [crates.io](https://crates.io/crates/weeger). It is a first release on top of Reede 0.9, and the API can change. Before you build on it:

- **Stores are in-memory.** For anything that must outlive the process, implement the store traits (`SignalStore`, `JudgementStore`, `GoldenStore`, `ConsumerStore`) for your database.
- **You connect the model.** weeger hands you approved lessons; putting them in the prompt is your code.
- **There is no hosted service or user interface** in this repository.

## Is it for you?

- **Yes**, if you write Rust and want people's corrections to change an agent only through evidence and approval.
- **Look at [Langfuse](https://langfuse.com/docs/evaluation/evaluation-methods/annotation-queues) or [LangSmith](https://docs.langchain.com/langsmith/annotation-queues)** if you want a ready-made interface where reviewers label traces.

[Apache-2.0](LICENSE).

[Contributing](CONTRIBUTING.md) | [Code of conduct](CODE_OF_CONDUCT.md) | [Security](SECURITY.md) | [Changelog](CHANGELOG.md)
