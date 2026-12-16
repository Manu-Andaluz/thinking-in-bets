# MVP-001: Create and visualize a Standard Bet

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want to record a belief, possible outcomes, and the probability of each outcome so I can make my uncertainty visible and inspect the futures I consider possible.

## Acceptance criteria

- A bet has a belief or forecast question.
- A bet has at least two mutually exclusive possible outcomes.
- Each outcome has a probability.
- The outcome probabilities total 100%; invalid totals are explained and cannot be saved.
- The bet is shown as a one-level tree from belief to possible outcomes.
- The visualization makes each outcome’s probability easy to read.

## Out of scope

- Conditional or deeper branches.
- Recording the actual outcome or scoring the forecast.
- Backcasting and other mental models.

## Completion notes

- Added a Rust HTTP server and a responsive browser interface for entering a belief and two or more mutually exclusive outcomes.
- The interface explains incomplete or invalid probability totals, disables visualization until the probabilities total 100%, and shows a one-level tree with each outcome's probability.
- Saving and reopening bets remain in MVP-002; SQLite will be introduced with that persistence work.
- Verified with `cargo fmt --check`, `cargo check`, `git diff --check`, a JavaScript syntax check, and a local HTTP smoke check for the home page, health endpoint, and 404 response.
