---
id: IF-7
title: Home page at /
type: http
module: MOD-1
method: GET
route: /
where:
  - src/TaskBoard.Api/Program.cs:8
  - src/TaskBoard.Api/wwwroot/index.html
documented: true
accepted: true
---

`UseDefaultFiles` followed by `UseStaticFiles` makes `GET /` answer with `wwwroot/index.html` (200, `text/html`). This is the address the README tells users to open ("Then open the address it prints"). Static-file headers such as `ETag` and `Last-Modified` come from the framework and depend on the file on disk.
