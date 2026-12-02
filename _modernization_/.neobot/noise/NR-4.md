---
id: NR-4
title: Last-Modified of static files
applies-to:
  - PC-33
  - PC-34
  - PC-35
  - PC-36
where: header Last-Modified
rule: matches
pattern: (Mon|Tue|Wed|Thu|Fri|Sat|Sun), [0-9]{2} (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) [0-9]{4} [0-9]{2}:[0-9]{2}:[0-9]{2} GMT
accepted: true
---

`UseStaticFiles` (`src/TaskBoard.Api/Program.cs:9`) sends the last-write time of the file in `wwwroot` as `Last-Modified`. That time is when NeoBot's copy of the commit was made, and NeoBot remakes `.neobot-source/` whenever it needs it, so the value changes from copy to copy. The rule keeps the header and checks it is an HTTP date.
