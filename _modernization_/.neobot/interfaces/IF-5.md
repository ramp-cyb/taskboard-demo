---
id: IF-5
title: Delete a task
type: http
module: MOD-1
method: DELETE
route: /api/tasks/{id}
where:
  - src/TaskBoard.Api/Program.cs:27
  - src/TaskBoard.Api/TaskStore.cs:78
  - README.md:28
documented: true
accepted: true
---

Removes the task with that id from DS-1 and returns 204 No Content. It returns 204 also when no task has that id: the result of `TaskStore.Delete` is ignored (`Program.cs:29`). `{id}` must be an integer. A deleted id is not reused.

Used by the ✕ button on each task in the page (`wwwroot/app.js:43`).
