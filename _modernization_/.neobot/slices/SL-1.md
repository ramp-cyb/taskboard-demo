---
id: SL-1
title: TaskBoard.Api web application
interfaces:
  - IF-1
  - IF-2
  - IF-3
  - IF-4
  - IF-5
  - IF-6
  - IF-7
  - IF-8
  - IF-10
cases:
  - PC-1
  - PC-2
  - PC-3
  - PC-4
  - PC-5
  - PC-6
  - PC-7
  - PC-8
  - PC-9
  - PC-10
  - PC-11
  - PC-12
  - PC-13
  - PC-14
  - PC-15
  - PC-16
  - PC-17
  - PC-18
  - PC-19
  - PC-20
  - PC-21
  - PC-22
  - PC-23
  - PC-24
  - PC-25
  - PC-26
  - PC-27
  - PC-28
  - PC-29
  - PC-30
  - PC-31
  - PC-32
  - PC-33
  - PC-34
  - PC-35
  - PC-36
  - PC-37
depends_on: []
ready: []
skeleton: true
accepted: true
---

Moves TaskBoard.Api web application (MOD-1, `src/TaskBoard.Api`) into the new code: IF-1 List tasks (GET /api/tasks); IF-2 Get one task (GET /api/tasks/{id}); IF-3 Add a task (POST /api/tasks); IF-4 Toggle a task done or not done (POST /api/tasks/{id}/toggle); IF-5 Delete a task (DELETE /api/tasks/{id}); IF-6 Export tasks as CSV (GET /api/tasks/export); IF-7 Home page at / (GET /); IF-8 Static files of the page (GET /{file}); IF-10 Application settings and launch profiles (file).

## Done when

Every case of this slice answers from the new code as it does from the old. The baseline adds the cases.
