---
id: PC-8
title: List tasks with status in capitals still filters to done tasks
interfaces:
  - IF-1
  - IF-4
writes: true
accepted: true
---

Task 2 is toggled done, then `GET /api/tasks?status=COMPLETED` answers 200 with task 2 only: the status value is compared ignoring case (`StringComparison.OrdinalIgnoreCase`, `src/TaskBoard.Api/TaskStore.cs:41`). Not in the README.

## Steps

```json
[
  { "method": "POST", "url": "http://localhost:5127/api/tasks/2/toggle" },
  { "method": "GET", "url": "http://localhost:5127/api/tasks?status=COMPLETED" }
]
```
