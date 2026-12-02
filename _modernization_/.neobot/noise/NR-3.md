---
id: NR-3
title: ETag of static files
applies-to:
  - PC-33
  - PC-34
  - PC-35
  - PC-36
where: header ETag
rule: matches
pattern: '"[0-9a-f]+"'
accepted: true
---

`UseStaticFiles` (`src/TaskBoard.Api/Program.cs:9`) computes the ETag of a file in `wwwroot` from the file's last-write time and length on disk, and writes it as a quoted hex number. The file's last-write time is the time NeoBot made its copy of the commit, and NeoBot remakes `.neobot-source/` whenever it needs it, so the value changes between copies. The new server cannot produce it either. The rule keeps the header and checks it is a quoted hex tag.
