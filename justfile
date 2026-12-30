set dotenv-load
set default-list

check:
    prek run --all-files

audit:
    prek run audit --all-files

test:
    prek run test --all-files --verbose

build:
    cargo build --release

ci:
    prek run --all-files

run:
    cargo run
