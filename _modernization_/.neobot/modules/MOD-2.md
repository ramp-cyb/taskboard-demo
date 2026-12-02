---
id: MOD-2
title: TaskBoard page (front end)
path: src/TaskBoard.Api/wwwroot
language: JavaScript
depends_on:
  - MOD-1
accepted: true
---

The single page users see: `index.html`, `app.js` and `styles.css`, hand-written with no framework, no build step and no package manifest. It is served by MOD-1 from the same origin and calls the API with relative URLs (`/api/tasks…`), so it only works when page and API share an address.

It lists tasks, adds a task with a title and a priority (Low, Medium — the default selection — or High), searches as the user types, filters with All / Active / Completed tabs, toggles a task done, deletes a task, shows "N remaining", and offers an Export link to `/api/tasks/export`. Its behaviour is described in IF-9.

The brief says to "keep the front end in react", but this page is not React; whether it is to be rebuilt in React or kept as it is is Q-1.
