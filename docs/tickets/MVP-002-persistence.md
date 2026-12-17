# MVP-002: Save and revisit bets

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want my bets saved and available later so I can revisit the beliefs and probabilities I recorded.

## Acceptance criteria

- A valid Standard Bet can be saved to a database.
- Saved bets remain available after closing and reopening the app.
- Manuel can browse saved bets and open one to review its belief, outcomes, probabilities, and visualization.
- Bets are presented in a useful order, such as most recently created first.

## Completion notes

- Added SQLite storage for beliefs, creation timestamps, and ordered outcomes, with server-side checks for complete bets and a 100% probability total.
- Added a saved bets list ordered newest first; selecting a bet reloads its outcomes and one-level probability tree.
- The database defaults to `thinking-bets.sqlite3` and can be moved with `THINKING_BETS_DATABASE`.
- Verified with `cargo fmt --check`, `cargo check`, `cargo build`, `git diff --check`, inline JavaScript syntax checking, and an HTTP smoke check for create, list, reopen, UTF-8 text, invalid-total rejection, and persistence after restarting the app.

## Out of scope

- Multi-user access or synchronization.
- Resolving bets or comparing probabilities with actual outcomes.
