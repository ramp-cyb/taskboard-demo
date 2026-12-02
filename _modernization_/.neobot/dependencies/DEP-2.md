---
id: DEP-2
name: .NET SDK
version: 8.0.400 (rollForward latestFeature)
ecosystem: system
where:
  - global.json
support: unsupported
used-by:
  - MOD-1
  - MOD-3
accepted: true
---

The toolset that builds, tests and runs both projects (`dotnet build`, `dotnet test`, `dotnet run`). `global.json` pins 8.0.400 and lets it roll forward to a later 8.0 feature band; SOURCE.md finds 8.0.428 on this machine.

## Why

The 8.0 SDK follows .NET 8's support, which ended on 10 November 2026 (see DEP-1); from general knowledge, not from the source.
