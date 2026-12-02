---
id: PC-7
title: List tasks with status=active leaves out a task that is done
interfaces:
  - IF-1
  - IF-4
writes: true
accepted: true
---

Task 2 is toggled done, then `GET /api/tasks?status=active` answers 200 with tasks 1 and 3 only, in id order (`src/TaskBoard.Api/TaskStore.cs:37-40`).

## Steps

```json
[
  { "method": "POST", "url": "http://localhost:5127/api/tasks/2/toggle" },
  { "method": "GET", "url": "http://localhost:5127/api/tasks?status=active" }
]
```
