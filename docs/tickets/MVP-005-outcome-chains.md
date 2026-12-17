# MVP-005: Link chains of possible outcomes

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want to connect an outcome to its possible next outcomes so I can represent how a decision may unfold over multiple steps.

## Acceptance criteria

- Manuel can add a set of mutually exclusive next outcomes beneath an existing outcome.
- Each branch is visibly connected to the outcome that leads to it.
- Probabilities are recorded for each sibling set and must total 100% before the bet can be saved.
- Manuel can edit or remove a branch while preserving the rest of the bet.
- Reopening a saved bet restores its full outcome chain.

## Scope

- This is future work beyond MVP 1's one-level Standard Bet tree.
- The feature extends Standard Bets; it does not add collaboration or bet resolution.

## Completion notes

- Added nested outcome branches with separate 100% probability validation for every sibling set, a connected tree preview, and branch removal that also removes descendants.
- Saved bets now persist parent relationships, migrate existing flat bets, and can be reopened and edited in place.
- Verified with `cargo fmt --check`, `cargo check`, `cargo test`, `cargo build`, inline JavaScript syntax validation, `git diff --check`, and a local HTTP smoke check covering legacy migration, nested save/reopen, invalid sibling totals, and in-place edits.
