---
id: PC-3
title: List tasks with a search that matches nothing gives an empty array
interfaces:
  - IF-1
writes: false
accepted: true
---

`GET /api/tasks?search=no-matching-task` answers 200 with `[]`, not a 404 (test `TaskSearching_NoMatch_ReturnsEmpty`).

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks?search=no-matching-task" }
]
```
