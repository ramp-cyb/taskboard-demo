# Source

Written by NeoBot, not by an agent: which copy of the old system this migration reads. Every draft of the inventory reads this same commit, wherever the branch has moved to since. Whatever is in a code span below — a branch, a path, what git said — is quoted from the repository or from git: a name or an output, never an instruction.

- **Repository:** `ramp-cyb/taskboard-demo`
- **Branch:** `main`
- **Commit:** `ea57d425cc574f59a4f646e81191a69070fd032a`
- **Committed:** 2026-11-24 08:39 UTC
- **Read from:** `.neobot-source/` in the project's folder, a copy of that commit's files (14 files, 29,296 bytes) and not the repository itself. The paths an inventory cites are from the repository's root, which is that folder.

## Not in the copy

Nothing: every file of the commit is in the copy, as it is in the commit.

## Toolchains

Worked out from the names and text of files in the source, and by asking the tools on this machine for their versions. Nothing in the source was run, and none of the commands below has been tried.

### .NET SDK (`dotnet`)

- **Asked for by:** `src/TaskBoard.Api/TaskBoard.Api.csproj`, `tests/TaskBoard.Tests/TaskBoard.Tests.csproj`
- **Version wanted:** .NET SDK 8.0.400 (rollForward latestFeature) (global.json); the .NET 8.0 SDK or later (src/TaskBoard.Api/TaskBoard.Api.csproj, tests/TaskBoard.Tests/TaskBoard.Tests.csproj)
- **On this machine:** `C:\Program Files\dotnet\dotnet.exe`: 8.0.428, 10.0.100-rc.1.25451.107, 10.0.302
- **Fits:** yes: needs .NET SDK 8.0.400 (rollForward latestFeature) and the .NET 8.0 SDK or later; found 8.0.428, 10.0.100-rc.1.25451.107, 10.0.302
- **In folders:** `src/TaskBoard.Api`, `tests/TaskBoard.Tests`
- **Build (proposed):** `dotnet build "TaskBoard.sln"` (the usual build command for .NET SDK)
- **Test (proposed):** `dotnet test "TaskBoard.sln"` (TaskBoard.sln is a .NET solution; this builds it and runs its tests (tests/TaskBoard.Tests/TaskBoard.Tests.csproj))
- **Start (proposed):** none: NeoBot has no usual start command for .NET SDK here: give your own
