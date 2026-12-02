---
id: IF-4
title: Toggle a task done or not done
type: http
module: MOD-1
method: POST
route: /api/tasks/{id}/toggle
where:
  - src/TaskBoard.Api/Program.cs:24
  - src/TaskBoard.Api/TaskStore.cs:67
  - README.md:27
documented: true
accepted: true
---

Flips the task's `isDone` in DS-1 and returns 200 with the updated task (as in IF-1); 404 with no body when no task has that id. Takes no body. `{id}` must be an integer.

Used by the checkbox on each task in the page (`wwwroot/app.js:26`).
