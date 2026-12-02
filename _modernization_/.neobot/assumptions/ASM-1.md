---
id: ASM-1
status: confirmed
---

The new server keeps tasks in memory only, as the old one does: lost on every restart, seeded at each start with the same three tasks in the same order (ids 1–3, see DS-1), with ids counting up from there and never reused.

Reasonable because TARGET.md keeps the data "as it is", and the old system's data is exactly this in-memory list (`src/TaskBoard.Api/TaskStore.cs`); the README says tasks are lost when the app stops.

If wrong (tasks must now survive a restart, or the seed tasks should go), the new server needs a real store or a different start state, and answers to the list, get and export calls will differ from the old system's.
