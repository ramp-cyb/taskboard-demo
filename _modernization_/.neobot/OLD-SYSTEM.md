# The old system

How NeoBot builds, tests, starts, resets and stops the old system. Written by NeoBot when the person confirmed these lines; change them on the migration's page, not here.

Confirmed: 2026-12-02T08:02:16Z, tried on commit ea57d425cc574f59a4f646e81191a69070fd032a

Folder: src/TaskBoard.Api
Build: `dotnet build -c Release -r win-x64 --self-contained false`
Test: `dotnet test ..\..\TaskBoard.sln`
Start: `dotnet bin\Release\net8.0\win-x64\TaskBoard.Api.dll --urls "http://localhost:5127;https://localhost:7290"`
Ready: http://127.0.0.1:5127/api/tasks, port 7290
Reset: `(stopped) cd .`
Stop: (end what the start command started)
