# Introduction

This repository is a working Laravel for Rust package and the environment used to develop it. It
can be used in two ways:

- as a template: copy it, run `scripts/init-package.sh`, and replace the sample with your package;
- as a published sample crate: `everything-laravel` is versioned, documented, and verified with
  `cargo publish --dry-run`.

Both paths are supported. The repository keeps the published-crate setup because the sample is
useful on its own, while template users can opt out as described in
[Releasing](releasing.md).

The project uses three names: the GitHub repository is `everything-laravel-rust`, the crate is
`everything-laravel`, and the package refers to itself as `everything` in commands, environment
variables, route and view namespaces, and type names.

A package is a library crate that depends on `laravel-rust` and integrates through a service
provider. The provider can register configuration, services, routes, middleware, views, assets,
migrations, commands, scheduled tasks, and error handling. Applications install the crate and add
the provider in `src/app.rs`.

The template keeps the database-backed pieces that almost every package needs:

- a provider that registers migrations, routes, views, assets, commands, a schedule, and errors;
- a typed configuration section read from environment variables;
- a singleton service resolved through the container;
- a discovered command with an option;
- a model, factory, and migration;
- a typed error with an HTTP status;
- a test application with an isolated database per test on SQLite, PostgreSQL, or MySQL;
- a playground application for real HTTP and browser checks;
- CI that checks formatting, lints, docs, packaging, the playground, and a freshly initialized
  template copy.

The sample `example_records` table, `Greeting` service, `/everything` route, and `everything:greet`
command exist only to prove that the environment works end to end. Replace them with your package's
domain.
