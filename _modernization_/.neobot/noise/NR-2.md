---
id: NR-2
title: createdAt of each task in a list
applies-to:
  - PC-1
  - PC-2
  - PC-4
  - PC-5
  - PC-7
  - PC-8
  - PC-9
  - PC-10
  - PC-11
  - PC-21
where: body $[*].createdAt
rule: matches
pattern: '[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{1,7})?Z'
accepted: true
---

Every task's `createdAt` is `DateTime.UtcNow` at the moment it is added (`src/TaskBoard.Api/TaskStore.cs:61`). The three seeded tasks are added when the store is built at start (`TaskStore.cs:21-26`), so their time changes with every start and every reset. System.Text.Json writes a UTC `DateTime` as ISO 8601 with a `Z`, with up to seven fractional digits and trailing zeros dropped. The rule keeps that format.

This rule covers list answers (a JSON array of tasks). NR-5 covers answers that are a single task.
