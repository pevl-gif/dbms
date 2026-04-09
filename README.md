# own-db

Minimal DBMS scaffold 

---

## Build

cargo build

---

## Run

cargo run -- --help
cargo run -- init --db ./demo-db
cargo run -- doctor --db ./demo-db

---

## Debug / Logging

Verbose (info logs):

cargo run -- --verbose init --db ./demo-db

Debug (debug logs):

cargo run -- --debug init --db ./demo-db

Environment:

RUST_LOG=debug cargo run -- init --db ./demo-db
LOG_LEVEL=debug cargo run -- init --db ./demo-db

---

## Tests

cargo test

---

## Example DB structure

demo-db/
  dbmeta.json
  data/
  wal/
  tmp/

---

## Quick demo

cargo build
cargo run -- init --db ./demo-db
cargo run -- doctor --db ./demo-db
