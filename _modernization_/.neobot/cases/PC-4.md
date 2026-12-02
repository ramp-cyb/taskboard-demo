---
id: PC-4
title: List tasks with an empty search, as the page sends it, gives every task
interfaces:
  - IF-1
writes: false
accepted: true
---

The page always sends `search`, empty when the box is empty (`src/TaskBoard.Api/wwwroot/app.js:8-10`). `GET /api/tasks?search=` answers 200 with all three seeded tasks: an empty or white-space search is no filter (`string.IsNullOrWhiteSpace`, `src/TaskBoard.Api/TaskStore.cs:33`).

## Steps

```json
[
  { "method": "GET", "url": "http://localhost:5127/api/tasks?search=" }
]
```
