---
id: ASM-4
status: confirmed
---

Every case starts from a freshly started old system: only the three seeded tasks (ids 1–3, none done), and the next id handed out is 4.

This is reasonable because the proposed Reset line is "(stopped) cd .". It does nothing itself, and it runs with the old system stopped, so the old system is started again before each case. The only state is the in-memory list (DS-1, ASM-1), so starting again puts it back to the seed.

If this is wrong and the process carries on between cases, the cases that use fixed ids (PC-7 to PC-11, PC-15, PC-24, PC-26, PC-27, PC-29, PC-32) and every case that lists tasks would see what earlier cases left behind. Their answers would then depend on the order the cases run in. A real reset would be needed: a restart, or deleting every task, though deleting cannot move the id counter back.
