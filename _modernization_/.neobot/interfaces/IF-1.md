---
id: IF-1
title: List tasks
type: http
module: MOD-1
method: GET
route: /api/tasks
where:
  - src/TaskBoard.Api/Program.cs:13
  - src/TaskBoard.Api/TaskStore.cs:28
  - README.md:24
documented: differs
accepted: true
---

Returns 200 with a JSON array of every task, ordered by id ascending.

Query parameters (both optional):
- `search` — keeps tasks whose title contains it, case-insensitively (ordinal ignore-case). Empty or whitespace-only means no filter.
- `status` — `active` keeps tasks not done, `completed` keeps tasks done (case-insensitive). Any other value, or none, means no filter. Both filters combine.

Each task is an object: `{"id": 1, "title": "Prepare the client demo", "priority": "High", "isDone": false, "createdAt": "<UTC time, ISO 8601 with Z>"}`. `priority` is one of `Low`, `Medium`, `High`. `createdAt` is set by the server when the task is added, so it differs on every run.

Used by the page (`wwwroot/app.js:10`), which always sends `search` (possibly empty) and sends `status` only when a tab other than All is chosen.

## How the documents differ

README's API table (`README.md:24`) shows only `?search=` ("Lists tasks, optionally filtered by title"). The `status` filter exists in the code and is not documented.
