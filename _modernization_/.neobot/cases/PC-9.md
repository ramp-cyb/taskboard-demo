---
id: PC-9
title: List tasks with an unknown status value ignores the filter
interfaces:
  - IF-1
  - IF-4
writes: true
accepted: true
---

Task 2 is toggled done, then `GET /api/tasks?status=bogus` answers 200 with all three tasks, the done one included: an unknown status is not refused and filters nothing (`src/TaskBoard.Api/TaskStore.cs:37-44`; test `Filtering_UnknownStatusValue_ReturnsAllTasks`).

## Steps

```json
[
  { "method": "POST", "url": "http://localhost:5127/api/tasks/2/toggle" },
  { "method": "GET", "url": "http://localhost:5127/api/tasks?status=bogus" }
]
```
