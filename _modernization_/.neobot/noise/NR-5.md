---
id: NR-5
title: createdAt of a single task
applies-to:
  - PC-7
  - PC-8
  - PC-9
  - PC-10
  - PC-11
  - PC-12
  - PC-15
  - PC-16
  - PC-17
  - PC-18
  - PC-19
  - PC-20
  - PC-24
  - PC-26
  - PC-27
where: body $.createdAt
rule: matches
pattern: '[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{1,7})?Z'
accepted: true
---

Answers that are one task (get, add, toggle) carry its `createdAt`. That is `DateTime.UtcNow` when the task was added: at start for the seeded tasks, at the request for new ones (`src/TaskBoard.Api/TaskStore.cs:21-26`, `:61`). It differs on every run. The format is the same as in NR-2.
