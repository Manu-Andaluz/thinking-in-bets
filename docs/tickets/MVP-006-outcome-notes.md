# MVP-006: Add notes to outcomes

**Status:** Done
**Type:** Feature

## User story

As Manuel, I want to attach a note to an outcome so I can record why I consider it plausible or what would make it happen.

## Acceptance criteria

- Manuel can add and edit an optional note on each outcome.
- Notes are associated with the correct outcome and shown when reviewing a bet.
- Notes are saved and restored when the bet is reopened.
- An outcome without a note remains valid and can be saved.

## Scope

- This is future work beyond MVP 1's belief, outcome, and probability fields.
- Notes are private text within a bet; no sharing or collaboration is introduced.

## Implementation notes

- Added an optional note field to each outcome, displayed with the outcome in the possibility tree and restored when a saved bet is reopened.
- Added a SQLite migration that gives existing outcomes an empty note by default.
- Verified with `cargo fmt --check`, `cargo check`, `cargo test`, and an HTTP save/reopen against a fresh SQLite database. The HTTP check covered a populated note with punctuation and an empty note.
