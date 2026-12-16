# MVP 1: Standard Bets

## Purpose

Build a personal decision-making tool based on ideas from Annie Duke’s *Thinking in Bets*. The software should help Manuel express uncertainty and examine possible futures instead of relying on a paper journal.

## Product direction

The long-term product is one comprehensive decision environment for multiple mental models. Different models can have different visual representations because they support different kinds of reasoning.

MVP 1 implements Standard Bets only. Backcasting and other models are future work.

## MVP user and platform

- **User:** Manuel, solo use for now.
- **Platform:** Browser or desktop is acceptable; choose the simpler implementation path.
- **Persistence:** A basic database is required. SQLite, PostgreSQL, or MySQL are acceptable.
- **Implementation:** Use a fast language such as Rust or an equivalent.
- **Visual direction:** Minimal, uncluttered, and polished, with smooth transitions.

## Standard Bet model

A bet contains:

- A belief or forecast question.
- A set of mutually exclusive possible outcomes.
- A probability for each outcome; probabilities must total 100%.

The MVP visualization maps one belief directly to its possible outcomes in a one-level tree.

## In scope

- Create a Standard Bet with its belief, outcomes, and probabilities.
- Validate that outcomes are mutually exclusive and probabilities total 100%.
- Visualize the belief and its outcome probabilities as a one-level tree.
- Save and load previous bets.
- Provide a focused, polished interface for the single-user workflow.

## Out of scope for MVP 1

- Backcasting or other mental models.
- Conditional or deeper branches within a bet.
- Recording actual outcomes, resolving bets, or scoring probability accuracy.
- Multi-user accounts or collaboration.

## Acceptance criteria

1. Manuel can create a bet with a belief and two or more possible outcomes.
2. Each outcome has a probability, and the complete set totals 100%.
3. The app presents the belief and outcomes in a readable one-level tree.
4. A saved bet remains available after leaving and returning to the app.
5. Manuel can browse and reopen saved bets.

## Decisions and open implementation choices

- Standard Bet is the first mental model.
- Different mental models can have different visual forms within one environment.
- MVP bets have mutually exclusive alternatives totaling 100%.
- MVP supports creating and revisiting bets; resolution and scoring are deferred.
- Choose the simpler browser or desktop approach during implementation planning.
- Select the concrete language, framework, and database during implementation planning, honoring the fast-language and persistence requirements.
