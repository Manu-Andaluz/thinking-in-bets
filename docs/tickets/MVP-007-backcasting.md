# MVP-007: Create Backcasting plans

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want to describe a desired future and work backward through the conditions and steps needed to reach it so I can assess whether that future is achievable.

## Acceptance criteria

- Manuel can create a Backcasting plan with a clearly stated desired future and target date.
- Manuel can add, edit, reorder, and remove the steps or conditions leading backward from that future to the present.
- The plan makes the backward sequence easy to review, including the connection between adjacent steps.
- A saved plan remains available after leaving and returning to the app.
- Backcasting plans can be browsed and reopened separately from Standard Bets.

## Scope

- This is a separate mental model beyond MVP 1, which implements Standard Bets only.
- A plan does not automatically become a bet or claim that its desired future is likely.

## Implementation notes

- Added a Backcasting view separate from Standard Bets, with a desired future, target date, and an ordered chain of conditions from the future toward today.
- Added controls to edit, reorder, add, and remove steps, plus a connected timeline preview that updates as the plan changes.
- Added independent SQLite tables and API routes for creating, updating, browsing, and reopening Backcasting plans. Existing Standard Bet records remain separate.
- Verified with `cargo fmt --check`, `cargo check`, `cargo build`, `cargo test`, `node --check` for the inline browser script, and an HTTP smoke check for creation, browsing, reopening, updating, order preservation, and invalid-date rejection. Reviewed the Backcasting screen and live preview in a browser.
