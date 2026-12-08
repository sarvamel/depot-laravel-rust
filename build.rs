//! Rebuilds the crate when embedded migrations, views, or assets change.

fn main() {
    for path in [
        "database/migrations",
        "tests/database/migrations",
        "resources/views",
        "public",
    ] {
        println!("cargo::rerun-if-changed={path}");
    }
}
