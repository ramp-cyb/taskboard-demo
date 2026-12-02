# rustboard — migration

Kept by NeoBot. Each stage of the migration is drafted by an AI agent, checked, reviewed, and approved by a person;
every draft and every decision is a commit here.

- `VISION.md` — the brief: what the migration is for.
- `SOURCE.md` — which commit of the old system's repository is read, written by NeoBot.
- `TARGET.md` — what the new system is built with, where its code goes and how it is built and tested, written by NeoBot from the person's choices.
- `INVENTORY.md` — what the old system is: languages, entry points, how it is built, started and tested.
- `modules/`, `interfaces/`, `datastores/`, `dependencies/` — the inventory's entries, each with where in the old system it is.
- `questions/`, `assumptions/` — what had to be asked, and what was assumed instead.

The old system's code is read from a copy NeoBot keeps beside these files while the inventory is drafted; it is never
part of this repository. One file per entry, named by its ID, with YAML front matter for what it links to. An entry
marked `accepted: true` is the person's: drafts leave it as it is.
