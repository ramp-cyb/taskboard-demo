---
id: PC-6
title: List tasks with status=completed when nothing is done gives an empty array
interfaces:
  - IF-1
writes: false
accepted: true
---

The undocumented `status` filter (`src/TaskBoard.Api/TaskStore.cs:41-44`): straight after a reset no task is done, so `GET /api/tasks?status=completed` answers 200 with `[]`.

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks?status=completed" }
]
```
