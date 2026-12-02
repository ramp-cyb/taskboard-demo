---
id: DEP-1
name: .NET 8 runtime and ASP.NET Core 8 shared framework
version: net8.0
ecosystem: system
where:
  - src/TaskBoard.Api/TaskBoard.Api.csproj
  - tests/TaskBoard.Tests/TaskBoard.Tests.csproj
support: unsupported
used-by:
  - MOD-1
  - MOD-3
accepted: true
---

The runtime both projects target (`<TargetFramework>net8.0</TargetFramework>`). The API uses `Microsoft.NET.Sdk.Web`, which brings in the ASP.NET Core 8 shared framework (minimal APIs, static files, System.Text.Json, Kestrel).

## Why

.NET 8 is a long-term-support release whose Microsoft support ended on 10 November 2026, before this inventory was written (2 December 2026). That date is from general knowledge of Microsoft's .NET support policy, not from anything in the source, and was not looked up.
