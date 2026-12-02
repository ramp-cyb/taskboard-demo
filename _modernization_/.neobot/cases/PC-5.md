---
id: PC-5
title: List tasks with a white-space-only search gives every task
interfaces:
  - IF-1
writes: false
accepted: true
---

`GET /api/tasks?search=%20%20` (two spaces) answers 200 with all three seeded tasks: white space alone is not a filter, though the search is not trimmed otherwise (`src/TaskBoard.Api/TaskStore.cs:33`). Not in the README or the tests.

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks?search=%20%20" }
]
```
