# Halogen demo

A [Laravel for Rust](https://laravel.com/rust) host app that mounts `halogen::Panel` at `/admin`. It is the app the integration and E2E tests run against. It was created from the Laravel for Rust skeleton (MIT, see `LICENSE.md`), with the Vite frontend removed so it runs without Node.

- `src/admin/`: the panel and its resources, for users, posts, categories and announcements.
- `src/policies/admin.rs`: `AdminPolicy::view_panel`, which decides who may enter the panel.
- `tests/admin*.rs`: the panel's HTTP feature tests. `tests/install.rs` runs `halogen:install` on the skeleton in `tests/fixtures`.
- `e2e/`: the browser tests, which drive the served app with headless Chromium.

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
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Log in at `http://127.0.0.1:8001/admin` as `test@example.com` with `password`.

## Running the E2E tests

Each script in `e2e/` says at its top which data it expects and how to run it. They load `playwright-core` from the path in `PLAYWRIGHT_CORE`, which isn't a dependency of the repository: install it in a scratch directory. `posts-table.mjs` expects `e2e/seed.sql` on top of the seeded database, and deletes records, so reseed before running it again.

```sh
PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 node examples/demo/e2e/reactivity.mjs
```
