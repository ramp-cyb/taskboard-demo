# Baseline

The cases are sent to the old system on http://localhost:5127, the port its `http` launch profile and the proposed start command use. Every case starts from the seeded state (ASM-4).

## How the cases cover the http interfaces

- IF-1 List tasks (GET /api/tasks): PC-1 (all, in id order), PC-2 (search ignoring case), PC-3 (no match), PC-4 (empty search, as the page sends it), PC-5 (white-space search), PC-6 (status=completed, none done), PC-7 (status=active), PC-8 (status in capitals), PC-9 (unknown status), PC-10 (status and search combined), PC-11 (order and ids after delete and add), PC-21 (nothing added after a refused add).
- IF-2 Get one task (GET /api/tasks/{id}): PC-12 (found), PC-13 (unknown id, 404), PC-14 (non-integer id, 404). Also read back in PC-15, PC-26 and PC-29.
- IF-3 Add a task (POST /api/tasks): PC-15 (201, Location, read back), PC-16 (no priority → Medium), PC-17 (title trimmed), PC-18 (empty title accepted), PC-19 (priority name ignoring case), PC-20 (priority as a number), PC-21 (unknown priority, 400), PC-22 (malformed JSON, 400), PC-23 (text/plain, 415), PC-24 (no title, 500, id used up), PC-25 (null title, 500). Also used in PC-11. As Q-3 answers, the 500 status is kept and its body is not compared.
- IF-4 Toggle (POST /api/tasks/{id}/toggle): PC-26 (done, kept), PC-27 (toggled back), PC-28 (unknown id, 404). Also used in PC-7 to PC-10.
- IF-5 Delete (DELETE /api/tasks/{id}): PC-29 (204, then gone), PC-30 (unknown id still 204), PC-31 (non-integer id, 404). Also used in PC-11 and PC-32.
- IF-6 Export as CSV (GET /api/tasks/export): PC-32 (headers, file name, header line and CRLF line end as Q-4 answers, with no tasks).
- IF-7 Home page (GET /): PC-33.
- IF-8 Static files (GET /{file}): PC-34 (/app.js), PC-35 (/styles.css), PC-36 (/index.html), PC-37 (unknown file, 404).

Noise rules: NR-1 (Date header, all cases), NR-2 and NR-5 (`createdAt` in lists and in single tasks), NR-3 and NR-4 (ETag and Last-Modified of static files).

## How state is kept apart

The only state is the in-memory task list and its id counter (DS-1). NeoBot runs the Reset line before every case with the old system stopped, so each case starts from a fresh process: the three seeded tasks and next id 4 (ASM-1, ASM-4). Every case sets up what it needs itself, for example toggling a task before filtering on status.

Cases that write: PC-7, PC-8, PC-9, PC-10, PC-11, PC-15, PC-16, PC-17, PC-18, PC-19, PC-20, PC-24, PC-25, PC-26, PC-27, PC-29, PC-32. PC-24 and PC-25 write even though they fail, because the failed add moves the id counter on.

All other cases only read. PC-21, PC-22, PC-23, PC-30 and PC-31 are refused before anything changes.

## Not covered

Every http interface of the inventory (IF-1 to IF-8) has at least one case. IF-9 (ui) and IF-10 (file) are not http interfaces and have no cases.

These parts of covered interfaces have no case:
- IF-6, the task lines of the CSV (Id, quoted Title, Priority, `True`/`False`, the `Created` time in round-trip format) and its quoting of commas, quotes and line feeds. Every task line ends with its `Created` time, which differs on every run. The export is a plain-text body, so no noise rule can reach part of it, and a rule on the whole body (`body $`) is not allowed. So PC-32 exports with no tasks. The line format stays described in IF-6 and in the old tests (`ExportTask_EscapesSpecialCharacters`), but no recording holds it.
- IF-3 with a priority number outside 0–2 (for example `7`). The enum converter is expected to accept it without checking. The brief does not ask to keep that, and Q-2 answers that this is a demo, so no case holds the new server to it.
- IF-8 for files other than the three in `wwwroot`. As Q-1 answers, the page is to be rebuilt in React, so the set of static files and their content (PC-34 to PC-36) will change. Those cases record the old page as it is.
