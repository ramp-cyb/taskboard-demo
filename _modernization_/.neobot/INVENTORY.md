# Inventory

## Overview

TaskBoard is a small task tracker. One ASP.NET Core 8 web application (`src/TaskBoard.Api`) does two things: it answers a JSON API under `/api/tasks` (list with search and status filters, get one, add, toggle done, delete, export as CSV), and it serves a single plain HTML/JavaScript page from `src/TaskBoard.Api/wwwroot` that uses that API. There is no login, no database and no background work.

Tasks live only in the server's memory (`TaskStore`, a singleton list guarded by a lock). Each start begins with the same three seeded tasks ("Prepare the client demo", "Review open pull requests", "Update the README", ids 1–3), and everything added or changed is lost when the process stops. Ids come from a counter that only goes up; a deleted id is never handed out again while the process runs.

A test project (`tests/TaskBoard.Tests`, xUnit) starts the app in memory with `WebApplicationFactory<Program>` and calls the API over HTTP.

The brief asks to move the server to Rust and to "keep the front end in react". The page in the source is not React: it is hand-written HTML, CSS and plain JavaScript with no framework and no package manifest (see Q-1).

## Languages and runtimes

- C# on .NET 8 (`<TargetFramework>net8.0</TargetFramework>` in `src/TaskBoard.Api/TaskBoard.Api.csproj` and `tests/TaskBoard.Tests/TaskBoard.Tests.csproj`), with nullable reference types and implicit usings on. The API uses the `Microsoft.NET.Sdk.Web` SDK, i.e. the ASP.NET Core 8 shared framework, with minimal APIs.
- .NET SDK pinned by `global.json` to 8.0.400 with `rollForward: latestFeature` (any 8.0 SDK at feature band 400 or later).
- JavaScript (browser, ES2017+ features such as `async`/`await`, template literals, `URLSearchParams`, `fetch`), HTML5 and CSS in `src/TaskBoard.Api/wwwroot`. No build step, bundler or npm manifest.
- Solution file `TaskBoard.sln` (Visual Studio 17 format) holds both projects.

## Entry points

- **Web application** — `src/TaskBoard.Api/Program.cs`: top-level statements build the host, register `TaskStore` as a singleton, turn on default and static files from `wwwroot`, map the `/api/tasks` routes and call `app.Run()`. `public partial class Program` exists so the tests can host it.
- **Launch profiles** — `src/TaskBoard.Api/Properties/launchSettings.json`: `http` (http://localhost:5127, the first profile, which `dotnet run` uses), `https` (https://localhost:7290 and http://localhost:5127) and `IIS Express` (http://localhost:39325, SSL port 44395). All set `ASPNETCORE_ENVIRONMENT=Development`.
- **Page** — `src/TaskBoard.Api/wwwroot/index.html`, served at `/`, with `app.js` and `styles.css`.
- **Tests** — `tests/TaskBoard.Tests/TaskApiTests.cs`, run by the xUnit runner.
- No scheduled jobs, workers, queues or command-line tools.

## Build, start and test

Build command: `dotnet build`
Test command: `dotnet test`
Start command: `dotnet run --project src/TaskBoard.Api`
Needs: .NET SDK 8.0.400 or a later 8.0 feature band (global.json, rollForward latestFeature; SOURCE.md finds 8.0.428 on this machine, which fits); the ASP.NET Core 8 runtime that comes with it; access to NuGet (or a warm package cache) to restore the test project's packages; TCP port 5127 free on localhost for the start command.

All three commands are the README's ("## Run" and "## Build and test"), typed in the repository root; `dotnet build` and `dotnet test` find `TaskBoard.sln` there, as it is the only solution or project file in the root. The start command uses the `http` launch profile, so the app listens on http://localhost:5127 (not the README's example address; see below). The tests host the app in memory and need no port.

## Tests that exist

One test project, `tests/TaskBoard.Tests`, with one class, `TaskApiTests.cs`: 14 test methods, 18 test cases in all (two theories of three cases each). All of them call the HTTP API through an in-memory `WebApplicationFactory<Program>` client, and share one app instance (and so one task list) across the class.

Covered:
- GET `/api/tasks`: seeded tasks present; `search` is case-insensitive (3 cases); no match gives an empty list; empty `search` gives all seeded tasks; `status=active`, `status=completed`, an unknown status (returns all), and `status` with `search` combined.
- GET `/api/tasks/{id}`: a missing id gives 404 (also used after delete).
- POST `/api/tasks`: 201 Created, title, priority and `isDone=false` returned.
- POST `/api/tasks/{id}/toggle`: a new task becomes done.
- DELETE `/api/tasks/{id}`: the task is gone afterwards.
- GET `/api/tasks/export`: `text/csv`, file name `tasks.csv`, header line, seeded title present; CSV quoting of a comma, a double quote and a line feed (3 cases).

Not tested by anything:
- GET `/api/tasks/{id}` for an existing task; the JSON shape and the `createdAt` format.
- POST without `priority` (defaults to Medium), with an unknown priority, with a missing or null `title`, title trimming, the `Location` header.
- Toggle of a missing id (404) and toggling back to not done.
- DELETE of a missing id (still 204).
- CSV line endings, `\r` in titles, the Done/Created columns' format.
- The static page, `app.js` and `styles.css`: there are no front-end tests of any kind.
- Ordering of results, and id numbering after deletes.

## Where the documents and the code disagree

- **`status` filter not documented.** README's API table lists `GET /api/tasks?search=` only; `Program.cs:13` and `TaskStore.cs:37-44` also take `status` (`active` or `completed`, case-insensitive; anything else is ignored). See IF-1.
- **CSV export not documented.** `GET /api/tasks/export` (`Program.cs:33-34`) is in the code and used by the page's Export link, but not in the README. See IF-6.
- **Address.** README says "open the address it prints (for example `http://localhost:5000`)"; `dotnet run` uses the first launch profile in `Properties/launchSettings.json`, which listens on `http://localhost:5127`. 5000 is only ASP.NET Core's default when no profile applies.
- **Brief and code.** The brief says to "keep the front end in react"; the front end in the source is plain HTML and JavaScript, with no React anywhere (see Q-1).

## Not inventoried

- Nothing is missing from the copy: SOURCE.md says every file of the commit is there (14 files).
- `.gitignore` was read but holds only the standard Visual Studio/.NET ignore list; it describes no part of the system.
- `src/TaskBoard.Api/wwwroot/styles.css` was read for completeness; it is only the page's look and holds no behaviour.
- No build outputs (`bin/`, `obj/`), NuGet lock files or package caches are in the source, so the exact transitive package versions restored are not known.
- How and where the old system is deployed and run outside a developer machine (hosting, reverse proxy, HTTPS, environment) is not in the source; nothing shows a production configuration beyond `appsettings.json`.
- Framework behaviour that the code relies on but does not spell out (System.Text.Json web defaults, ASP.NET Core error responses, `Environment.NewLine` in the CSV) is described from knowledge of .NET 8, not from anything in the source, and nothing has been run to confirm it.
