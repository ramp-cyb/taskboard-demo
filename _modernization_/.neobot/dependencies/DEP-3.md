---
id: DEP-3
name: Microsoft.AspNetCore.Mvc.Testing
version: 8.0.11
ecosystem: NuGet
where:
  - tests/TaskBoard.Tests/TaskBoard.Tests.csproj
support: unsupported
used-by:
  - MOD-3
accepted: true
---

Provides `WebApplicationFactory<Program>`, which the tests use to host the API in memory and get an `HttpClient` to it.

## Why

It is the ASP.NET Core 8 testing package and shares .NET 8's support, which ended on 10 November 2026 (see DEP-1); 8.0.11 is also not the last 8.0 patch. From general knowledge, not from the source.
