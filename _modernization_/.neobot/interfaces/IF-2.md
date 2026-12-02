---
id: IF-2
title: Get one task
type: http
module: MOD-1
method: GET
route: /api/tasks/{id}
where:
  - src/TaskBoard.Api/Program.cs:15
  - src/TaskBoard.Api/TaskStore.cs:49
  - README.md:25
documented: true
accepted: true
---

Returns 200 with the task (the object described in IF-1) whose id matches, or 404 with no body when there is none. `{id}` must be an integer (`{id:int}` route constraint); a non-integer id matches no route and also gives 404.
