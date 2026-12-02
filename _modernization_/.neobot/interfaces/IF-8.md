---
id: IF-8
title: Static files of the page
type: http
module: MOD-1
method: GET
route: /{file}
where:
  - src/TaskBoard.Api/Program.cs:9
  - src/TaskBoard.Api/wwwroot/index.html
  - src/TaskBoard.Api/wwwroot/app.js
  - src/TaskBoard.Api/wwwroot/styles.css
documented: true
accepted: true
---

`UseStaticFiles` serves every file in `wwwroot` at its own name: today `/index.html`, `/app.js` and `/styles.css`, with content types from the file extension. A name that is no file and matches no API route gets 404 with no body. The README mentions the page in `wwwroot/` ("the page (`wwwroot/`)").
