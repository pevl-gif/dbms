# own-db

Minimal DBMS scaffold

---

## Build

```bash
cargo build
```

---

## Run

```bash
cargo run -- --help
cargo run -- init --db ./demo-db
cargo run -- doctor --db ./demo-db
```

---

## Debug / Logging

### Verbose (info logs)

```bash
cargo run -- --verbose init --db ./demo-db
```

### Debug (debug logs)

```bash
cargo run -- --debug init --db ./demo-db
```

### Environment

```bash
RUST_LOG=debug cargo run -- init --db ./demo-db
LOG_LEVEL=debug cargo run -- init --db ./demo-db
```

---

## Tests

```bash
cargo test
```

---

## Example DB structure

```text
demo-db/
├── dbmeta.json
├── data/
├── wal/
└── tmp/
```

---

## Quick demo

```bash
cargo build
cargo run -- init --db ./demo-db
cargo run -- doctor --db ./demo-db
```

