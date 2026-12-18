# KOY Agents Core

The logic behind [KOY Agents](https://github.com/https-afliz-com/afliz-koy-agents-release): how an agent runs, what waits for your approval, and what it learns from your reviews. It is published so you can read it, test it and report problems.

**Source available, not open source.** The licence is the [Business Source License 1.1](LICENSE). Each version becomes GPL 2.0 or later on its Change Date.

## Try it

```bash
cargo run --example review
```

A pretend model plans a day, its result waits for review, a redo teaches it a rule, and an approved note is added to a pretend app. Nothing leaves the program.

```bash
cargo test
```

## Where to look

| File | What it decides |
| --- | --- |
| `src/runtime.rs` | Runs, workflows, approvals, reviews and trust levels |
| `src/connectors.rs` | What an agent may do outside KOY, and what the review shows |
| `src/learning.rs`, `src/questions.rs` | How notes and edits become rules and checks |
| `src/privacy.rs` | Masking personal details before a model sees them |
| `src/sandbox.rs` | Running a WebAssembly module with no access to the computer |
| `src/chat.rs`, `src/assistant.rs` | The built-in chat and Assistant |
| `src/driver.rs` | The smallest host, for the example and tests |

## What isn't here

This is not the whole app. The parts that touch the network, files, keychain or other apps aren't included. Neither are the real connectors, sign-in, licensing, plan limits, the AI router, device sharing, KOY Lab, department templates or the window. A review of this code says nothing about those parts.

Core is adapted from the app's code and differs from it in places. The main one is `src/connectors.rs`: the app handles each connector separately.

## Known limits

- Some checks only show a rule the model was given, such as the language or a free-text note. They always show as passed.
- Masking works by patterns, so it can miss personal details.
- Text an agent reads can try to steer the model. The protection is the review, not the prompt.
