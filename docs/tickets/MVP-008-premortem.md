# MVP-008: Run Premortem reviews

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want to imagine that a decision or plan has failed and record plausible causes so I can identify risks before committing.

## Acceptance criteria

- Manuel can start a Premortem for a decision or plan and state the imagined failure and time horizon.
- Manuel can record multiple possible causes of failure and edit or remove them.
- Manuel can record a response or mitigation for each cause.
- The review can be saved, browsed, and reopened later.
- A Premortem is clearly presented as a distinct review model, not as a resolved Standard Bet.

## Scope

- This is a separate mental model beyond MVP 1, which implements Standard Bets only.
- The feature records possible failure causes and responses; it does not predict or score actual outcomes.

## Implementation notes

- Added a distinct Premortem model with its own editor, risk preview, saved-review list, and reopen/edit flow.
- Persisted reviews and ordered cause/response pairs in dedicated SQLite tables, separate from Standard Bets and Backcasting plans.
- Validation requires a decision or plan, time horizon, imagined failure, and at least one cause with a response.
- Verification: `cargo fmt`, `cargo check`, JavaScript syntax check, and `git diff --check` passed. A local HTTP smoke check could not run because the sandbox denied binding to loopback.
