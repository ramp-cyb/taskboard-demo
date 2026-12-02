---
id: MOD-3
title: TaskBoard.Tests API tests
path: tests/TaskBoard.Tests
language: C#
depends_on:
  - MOD-1
accepted: true
---

xUnit test project that references `src/TaskBoard.Api/TaskBoard.Api.csproj` and hosts the application in memory with `WebApplicationFactory<Program>` (`TaskApiTests.cs`). Its 14 test methods (18 cases) call the HTTP API only; INVENTORY.md's "Tests that exist" lists what they cover and what they do not.

What a migration must know: the tests share one app instance and one task list across the class (`IClassFixture`), so some depend on the seeded tasks still being there (for example `TaskSearching_CaseInsensitive` expects exactly one task matching "prepare"). They are written against the .NET types (`TaskItem`, `NewTask`) and cannot run against a server in another language as they stand; they are a description of expected behaviour for the new code, not a suite it can reuse.
