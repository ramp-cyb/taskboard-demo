---
id: IF-9
title: TaskBoard screen
type: ui
module: MOD-2
where:
  - src/TaskBoard.Api/wwwroot/index.html
  - src/TaskBoard.Api/wwwroot/app.js
  - src/TaskBoard.Api/wwwroot/styles.css
documented: true
accepted: true
---

The one screen of the system, in the browser.

- **Header**: "TaskBoard" and "N remaining", the count of not-done tasks in the list as last loaded.
- **Add form**: a title box ("What needs doing?") and a priority select (Low, Medium selected, High); Add posts to IF-3, clears the title and reloads the list. An empty title is sent as it is.
- **Search box**: reloads the list through IF-1 on every keystroke.
- **Export link**: downloads `/api/tasks/export` (IF-6) as `tasks.csv`.
- **Tabs**: All, Active, Completed set the `status` filter for IF-1 and reload.
- **Task rows**: a checkbox that toggles the task (IF-4), the title (struck through when done), a coloured priority label, and a ✕ button that deletes (IF-5) and reloads.

Behaviour as the code has it: after a toggle the page only flips the row's style; it does not reload, so the "remaining" count is not updated and, under the Active or Completed tab, the toggled task stays in view until the next reload. Errors from the API are not handled or shown.

The README calls it "a plain HTML page"; the brief calls the front end React, which it is not (Q-1).
