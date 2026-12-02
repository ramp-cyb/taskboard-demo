---
id: PC-2
title: List tasks with search matches the title ignoring case
interfaces:
  - IF-1
writes: false
accepted: true
---

`GET /api/tasks?search=PREPARE` answers 200 with only task 1, "Prepare the client demo": the search keeps titles that contain the text, ordinal ignore-case (`src/TaskBoard.Api/TaskStore.cs:33-36`), as the test `TaskSearching_CaseInsensitive` expects.

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks?search=PREPARE" }
]
```
