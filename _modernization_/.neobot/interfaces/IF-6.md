---
id: IF-6
title: Export tasks as CSV
type: http
module: MOD-1
method: GET
route: /api/tasks/export
where:
  - src/TaskBoard.Api/Program.cs:33
  - src/TaskBoard.Api/TaskStore.cs:86
  - src/TaskBoard.Api/wwwroot/index.html:27
documented: false
accepted: true
---

Returns 200 with every task as CSV, as a download: `Content-Type: text/csv; charset=utf-8` and `Content-Disposition` attachment with file name `tasks.csv`. The search and status filters do not apply.

Body:
- Header line `Id,Title,Priority,Done,Created`, then one line per task ordered by id.
- `Title` is quoted with double quotes, inner quotes doubled, when it contains a comma, a double quote, a CR or an LF; otherwise written as it is (`TaskStore.cs:108`).
- `Priority` is `Low`, `Medium` or `High`; `Done` is `True` or `False` (.NET's bool text); `Created` is the UTC time in .NET's round-trip format `"o"` (for example `2026-12-02T10:15:30.1234567Z`, seven fractional digits).
- Lines end with `StringBuilder.AppendLine`, i.e. the host's newline: CRLF on Windows, LF on Linux (see Q-4). The body is the UTF-8 bytes of the string, with no byte-order mark from the code itself.

Linked from the page's Export link (`index.html:27`).

Not in the README's API table.
