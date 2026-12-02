---
id: ASM-3
status: confirmed
---

Nothing but the TaskBoard page and the project's own tests calls the API.

Reasonable because the source has no client library, no API documentation beyond the README table, no authentication and no CORS, and the only callers in the source are `src/TaskBoard.Api/wwwroot/app.js` and `tests/TaskBoard.Tests/TaskApiTests.cs`.

If wrong, those other callers must be named, and every behaviour they rely on (including the undocumented `status` filter and CSV export) must be checked against them.
