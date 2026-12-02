---
id: PC-1
title: List tasks gives the three seeded tasks, ordered by id
interfaces:
  - IF-1
writes: false
accepted: true
---

`GET /api/tasks` with no query answers 200 with a JSON array of the three tasks the store seeds at start (ids 1–3, "Prepare the client demo" High, "Review open pull requests" Medium, "Update the README" Low), each `isDone: false`, in id order, with camelCase names and the priority as a string (`src/TaskBoard.Api/TaskStore.cs:21-26`, `:45`). Per ASM-1 the seed is part of the behaviour. `createdAt` is the start time (NR-2).

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks" }
]
```
