# Instructions for AI assistants

Follow these instructions for every task in this repository.

## Work from a ticket

- Before changing the project, find the ticket that covers the requested work in `docs/tickets/` and read its acceptance criteria.
- If no ticket covers the work, create one in `docs/tickets/` and add it to `docs/tickets/README.md` before implementation. Use the next available ID and a descriptive filename.
- Update the ticket status to **In Progress** when work starts and **Done** only after its acceptance criteria are met.
- Keep the ticket index and the ticket file in sync. Record any relevant implementation notes or verification in the ticket.

## Implement and finish the work

- Follow `docs/mvp.md` and the relevant ticket. If instructions conflict or the requested scope is unclear, ask the user before making a consequential assumption.
- Make the requested change complete, focused, and consistent with the existing project. Do not claim unfinished acceptance criteria are complete.
- Verify the change using the checks appropriate to the work and report what was checked and any remaining limitations.
- When the ticket is complete, mark it **Done**, then commit the completed work with a clear commit message and push the commit to the configured remote.
- If a commit or push cannot be completed, explain the specific blocker and leave the ticket status accurate.

## Project documentation

- Keep project guidance and ticket records concise, current, and linked from the relevant index or README.
- Preserve the product scope in `docs/mvp.md`; do not add out-of-scope product features without user direction.
