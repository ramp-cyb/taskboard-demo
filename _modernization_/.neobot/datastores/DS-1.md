---
id: DS-1
title: In-memory task list
type: in-memory list
engine: none (a List<TaskItem> in the process)
where:
  - src/TaskBoard.Api/TaskStore.cs
  - src/TaskBoard.Api/Program.cs:5
used-by:
  - MOD-1
accepted: true
---

All tasks, held by `TaskStore`, a singleton registered in `Program.cs:5`. Nothing is written to disk or to any database; every task is lost when the process stops (the class comment and the README say so too). Access is serialised with one lock.

At each start the constructor adds three tasks, in this order, so they get ids 1, 2 and 3:

| id | title | priority |
|---|---|---|
| 1 | Prepare the client demo | High |
| 2 | Review open pull requests | Medium |
| 3 | Update the README | Low |

Their `createdAt` is the start time.

## Schema

`TaskItem` record (`TaskStore.cs:10`):
- `Id` — int. From a counter `_nextId` that starts at 1 and goes up by one per add; never reused after a delete while the process runs.
- `Title` — string, trimmed on add. No length limit or uniqueness in the code; may be empty.
- `Priority` — enum `Low`, `Medium`, `High` (`TaskStore.cs:8`); `Medium` when the request leaves it out.
- `IsDone` — bool, false on add, flipped by toggle.
- `CreatedAt` — `DateTime`, `DateTime.UtcNow` on add; never changed.

Also kept: `_nextId`, the next id to hand out. There is no update of title or priority after a task is added.

Not known: any size limit, and whether anything outside this process ever kept tasks (the source shows nothing).
