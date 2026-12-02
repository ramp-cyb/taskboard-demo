---
id: DEP-4
name: xunit
version: 2.5.3
ecosystem: NuGet
where:
  - tests/TaskBoard.Tests/TaskBoard.Tests.csproj
support: outdated
used-by:
  - MOD-3
accepted: true
---

The test framework: `[Fact]`, `[Theory]`, `[InlineData]`, `IClassFixture` and `Assert` in `TaskApiTests.cs`; `Xunit` is a global using in the project file. Later 2.x releases and xUnit v3 exist.
