---
id: MOD-1
title: TaskBoard.Api web application
path: src/TaskBoard.Api
language: C#
depends_on: []
accepted: true
---

The ASP.NET Core 8 minimal-API application. `Program.cs` builds the host, registers `TaskStore` as a singleton, serves the static page from `wwwroot` (`UseDefaultFiles`, `UseStaticFiles`) and maps the routes under `/api/tasks`: list, get, add, toggle, delete and CSV export (IF-1 to IF-6). `TaskStore.cs` holds the task records, the `Priority` enum and the in-memory store (DS-1).

What a migration must know:
- JSON uses ASP.NET Core's web defaults: camelCase property names (`id`, `title`, `priority`, `isDone`, `createdAt`), and `Priority` is written and read as a string (`JsonStringEnumConverter` on the enum, `TaskStore.cs:7`).
- All routes that take an id use the `{id:int}` constraint, so a non-integer id matches no route and gets a 404 with no body; this is also why `/api/tasks/export` is not taken for an id.
- No authentication, authorisation, CORS, HTTPS redirection or error-handling middleware is configured (`Program.cs`), so unhandled errors are ASP.NET Core's defaults (developer exception page under `ASPNETCORE_ENVIRONMENT=Development`, which every launch profile sets).
- Configuration is `appsettings.json` (log levels and `AllowedHosts: *`) and `Properties/launchSettings.json` (IF-10).
- The `wwwroot` page is its own module (MOD-2), but it is served by this application at the same origin.
