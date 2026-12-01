# Halogen demo

A [Laravel for Rust](https://laravel.com/rust) host app that mounts `halogen::Panel` at `/admin`. It is the app the integration and E2E tests run against. It was created from the Laravel for Rust skeleton (MIT, see `LICENSE.md`), with the Vite frontend removed so it runs without Node.

- `src/admin/`: the panel and its resources.
- `src/policies/admin.rs`: `AdminPolicy::view_panel`, which decides who may enter the panel.
- `tests/admin.rs`: the panel's HTTP feature tests.

## Running the tests

The tests need Postgres. `DATABASE_URL` is read from the environment, and each test gets its own copy of the database:

```sh
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo test -p halogen-demo
```

## Serving the app

```sh
cp examples/demo/.env.example examples/demo/.env
cd examples/demo
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve --port 8001
```
