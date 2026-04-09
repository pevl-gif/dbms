# own-db

## build
cargo build

## run
cargo run -- --help
cargo run -- init --db ./demo-db
cargo run -- doctor --db ./demo-db

## debug / logging

# verbose (info logs)
cargo run -- --verbose init --db ./demo-db

# debug (debug logs)
cargo run -- --debug init --db ./demo-db

# via environment variable (recommended)
RUST_LOG=debug cargo run -- init --db ./demo-db

# alternative env variable
LOG_LEVEL=debug cargo run -- init --db ./demo-db

## test
cargo test
