---
id: IF-3
title: Add a task
type: http
module: MOD-1
method: POST
route: /api/tasks
where:
  - src/TaskBoard.Api/Program.cs:18
  - src/TaskBoard.Api/TaskStore.cs:12
  - src/TaskBoard.Api/TaskStore.cs:57
  - README.md:26
documented: true
accepted: true
---

Takes a JSON body `{"title": "...", "priority": "Low" | "Medium" | "High"}` and adds a task to DS-1. The title is trimmed of leading and trailing white space; `priority` may be left out and then is `Medium` (`NewTask`, `TaskStore.cs:12`). The new task gets the next id, `isDone: false` and `createdAt` set to the current UTC time.

Answers 201 Created, with a `Location` header `/api/tasks/{id}` and the new task (as in IF-1) as the body.

Not shown by the source and not tested, read from how ASP.NET Core 8 binds a body: an unknown priority string or malformed JSON gives 400; a body with no `title` (or `"title": null`) reaches `request.Title.Trim()` with a null and fails with 500 (see Q-3). An empty title is accepted. The enum converter also accepts priorities as numbers (0, 1, 2).

Used by the page's add form (`wwwroot/app.js:55`).
