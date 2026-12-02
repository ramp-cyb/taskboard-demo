---
id: NR-1
title: Date header
applies-to: all
where: header Date
rule: matches
pattern: (Mon|Tue|Wed|Thu|Fri|Sat|Sun), [0-9]{2} (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) [0-9]{4} [0-9]{2}:[0-9]{2}:[0-9]{2} GMT
accepted: true
---

Kestrel, the ASP.NET Core server that `WebApplication.CreateBuilder` sets up (`src/TaskBoard.Api/Program.cs:4`), adds a `Date` header to every answer with the time it is sent. Nothing in the source turns it off. It is never the same on two runs. The rule keeps the header and checks it is an HTTP date (RFC 1123, GMT).
