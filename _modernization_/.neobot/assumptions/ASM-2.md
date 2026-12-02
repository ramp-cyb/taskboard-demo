---
id: ASM-2
status: confirmed
---

The page and the API must stay on the same origin: the server that answers `/api/tasks` also serves the page at `/`.

Reasonable because the page calls the API with relative URLs only (`src/TaskBoard.Api/wwwroot/app.js`, `index.html:27`) and the old server configures no CORS (`src/TaskBoard.Api/Program.cs`).

If wrong (the front end is to be hosted apart from the API), the API will need CORS and the page an API base address, neither of which exists today.
