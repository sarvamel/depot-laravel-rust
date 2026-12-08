set shell := ["bash", "-cu"]

# Run the package test suite against SQLite in memory.
test:
    cargo test -p everything-laravel --all-targets --features sqlite
    cargo test -p everything-laravel --doc --features sqlite

# Run the playground smoke tests.
test-playground:
    cargo test -p playground

# Run the same suite against PostgreSQL.
test-pg:
    docker compose up -d --wait postgres
    TEST_DATABASE_URL=postgres://postgres:password@127.0.0.1:5433/package_test cargo test -p everything-laravel --all-targets --features postgres

# Run the same suite against MySQL.
test-mysql:
    docker compose up -d --wait mysql
    TEST_DATABASE_URL=mysql://root:password@127.0.0.1:3307/package_test cargo test -p everything-laravel --all-targets --features mysql

# Copy the template, initialize it, and run its tests.
test-template:
    tmp="$(mktemp -d)" && trap 'rm -rf "$tmp"' EXIT && tar --exclude=.git --exclude=target --exclude=playground/.env -cf - . | tar -xf - -C "$tmp" && cd "$tmp" && scripts/init-package.sh acme-laravel acme && cargo test -p acme-laravel --all-targets --features sqlite && cargo test -p acme-laravel --doc --features sqlite

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

fmt:
    cargo fmt --all

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p everything-laravel --features sqlite

package:
    cargo package -p everything-laravel --list

# Verify the crate as crates.io builds it, without uploading.
publish-dry-run:
    cargo publish -p everything-laravel --dry-run --features sqlite

# Publish the crate to crates.io.
publish:
    cargo publish -p everything-laravel --features sqlite

# Run the checks CI runs on a pull request.
ci: lint test test-playground docs publish-dry-run

# Run every database and template check. Requires Docker.
ci-full: ci test-pg test-mysql test-template

# Create playground/.env and a fresh APP_KEY.
setup:
    cd playground && cargo run -p playground -- key:generate

migrate:
    cargo run -p playground -- migrate

serve:
    cargo run -p playground

# Requires cargo-watch.
dev:
    cargo watch -w src -w playground/src -w database/migrations -w resources -w public -x 'run -p playground'

routes:
    cargo run -p playground -- route:list

queue:
    cargo run -p playground -- queue:work

schedule:
    cargo run -p playground -- schedule:work

db-up:
    docker compose up -d --wait

db-down:
    docker compose down
