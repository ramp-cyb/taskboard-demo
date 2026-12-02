# Target

Written by NeoBot from what the person chose for the new system. Agents read it; only NeoBot changes it.

## Target stack

rust

## Route

Rebuild beside the old system, a slice at a time. The old system stays as it is: it is the reference for what the new one must do.

## Where the new code goes

`_modernization_/`, in the old system's own repository. The only place in this version of NeoBot.

## Data

Kept as it is: the new code reads and writes the same data, in the same place and the same format. The only choice in this version of NeoBot.

## Public interfaces

Kept exactly: every interface the inventory lists answers the same requests with the same answers.

## Build and test

Verify command: `cargo test`
Needs: Rust, cargo

Run from `_modernization_/`. Confirmed by the person on the migration's Target card.
