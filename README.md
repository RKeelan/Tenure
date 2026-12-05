# Tenure

[![CI](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml/badge.svg)](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml)

Tenure is a city builder and simulator for pre-modern settlements.

## Layout

* `crates/tenure-core` holds the data model: the city document, rulesets, geometry, identifiers, queries and validation.
* `crates/tenure-sim` is the simulation, which advances a city a day at a time.
* `crates/tenure-gen` generates filler for the parts of a city nobody authored.
* `crates/tenure-export` draws the flat maps as SVG.
* `crates/tenure-server` holds a city in memory, runs the simulation and serves the client.
* `crates/tenure` is the command-line program.
* `client/` is the web client, in TypeScript with Three.js, built with Bun.

## Commands

From the repository root, for the Rust workspace:

- `cargo build`—build
- `cargo test`—run the tests
- `cargo llvm-cov --all-targets --fail-under-lines 75`—run the tests with coverage
- `cargo fmt --all`—format
- `cargo clippy --all-targets -- -D warnings`—lint
- `cargo deny check`—check dependencies for advisories, licences and wildcard versions

From `client/`, for the web client:

- `bun install`—install dependencies
- `bun ./index.html`—serve the client with Bun's dev server
- `bun run build`—bundle into `dist/`
- `bun test`—run the tests with coverage
- `bun run lint`, `bun run lint:pkg`—lint the code and `package.json`
- `bun fmt`—format; `bun fmt --check` checks without writing
- `bun check`—type check
