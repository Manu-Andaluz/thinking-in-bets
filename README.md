# Thinking Bets

A personal decision-making tool inspired by Annie Duke’s *Thinking in Bets*. It helps Manuel make beliefs and uncertainty explicit, explore possible futures, and revisit past decisions.

## MVP 1

The first release focuses on **Standard Bets**: record a belief, define mutually exclusive possible outcomes, assign probabilities that total 100%, and view the forecast as a simple one-level tree. Bets can be saved and revisited.

Backcasting has a separate view for tracing a desired future backward through the conditions needed to reach it. Other mental models may use their own visual forms within the same broader decision environment.

## Run locally

Install Rust, then run `cargo run` from the project directory and open [http://127.0.0.1:3000](http://127.0.0.1:3000). Set `THINKING_BETS_ADDRESS` to change the listening address.

Create a Standard Bet, save it to SQLite, and reopen it from the saved bets list. The database is created as `thinking-bets.sqlite3` in the working directory. Set `THINKING_BETS_DATABASE` to choose another path.

## Project docs

- [AI assistant instructions](AGENTS.md) — ticket-first workflow and project delivery requirements.
- [MVP brief](docs/mvp.md) — scope, decisions, and acceptance criteria.
- [Ticket index](docs/tickets/README.md) — MVP feature tickets and status.
