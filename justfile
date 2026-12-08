set shell := ["bash", "-cu"]

# Run the whole test suite, including doc tests and the playground.
test:
    cargo test --workspace --all-targets
    cargo test -p depot-laravel --doc

# Run the playground smoke tests.
test-playground:
    cargo test -p playground

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

fmt:
    cargo fmt --all

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p depot-laravel

package:
    cargo package -p depot-laravel --list

# Verify the crate as crates.io builds it, without uploading.
publish-dry-run:
    cargo publish -p depot-laravel --dry-run

# Publish the crate to crates.io.
publish:
    cargo publish -p depot-laravel

# Run the checks CI runs on a pull request.
ci: lint test docs publish-dry-run

# Create playground/.env and a fresh APP_KEY.
setup:
    cd playground && cargo run -p playground -- key:generate

serve:
    cargo run -p playground

# Requires cargo-watch.
dev:
    cargo watch -w src -w playground/src -x 'run -p playground'

routes:
    cargo run -p playground -- route:list

queue:
    cargo run -p playground -- queue:work

schedule:
    cargo run -p playground -- schedule:work
