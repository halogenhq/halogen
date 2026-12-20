# P57: Dev-time MCP

- **Status:** done (#306)
- **Effort:** about 5.5 d for T57.1–T57.4
- **Source:** `roadmap/research/ai-and-mcp-2026-12-05.md` (section 8); D46, D52, D68
- **Milestone:** M6 (D53, D60), wave Y4
- **Depends on:** P41 (T41.1's `halogen:doctor` report and T41.4's schema snapshots, done in wave H), P19 (T19.2's bundled docs and agent skill, done), P18 (T18.1's plugin registry, which the inventory reads, done). P55 T55.2–T55.3 add each resource's AI access and the JSON Schemas of its inputs to the tools once P55 has landed.
- **Upstream:** none required. The local command uses rmcp over stdio and `halogen:install --agents` writes the bundled skill.
- **Priority:** must-v1, stable at 1.0 (D52, D60, D68), in wave Y4
- **Goal:** a coding agent that builds or changes a Halogen panel reads Halogen's docs for the installed version, each resource's declaration, the schema a page emits and the doctor's findings, through the local MCP server. Filament's AI support is a Boost skill and Boost's docs search ([Filament 5.x AI](https://filamentphp.com/docs/5.x/introduction/ai.md)); Halogen adds tools that read the running application's panels.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T57.1 | **The local server.** A local MCP server named `halogen`, which a developer starts with `cargo run --features halogen/dev-mcp -- halogen:mcp`: a console command that serves it over rmcp 3.x's stdio transport (the `server` and `transport-io` features) in the booted application, running each call in `Application::scope(..)` so the panels, models and configuration resolve in rmcp's tasks. Every tool is read-only, and the server lists no tool and answers an error that says why unless `APP_ENV` is `local` or `testing`, as Laravel Boost does. It never reads a record (D52). | `rust/halogen/src/dev_mcp/{mod,server}.rs` (new), `rust/halogen/src/console/{mod,mcp}.rs`, `rust/halogen/Cargo.toml` (`rmcp`) | done |
| T57.2 | **Tools.** See the notes below. | `rust/halogen/src/dev_mcp/tools/**` (new), `rust/halogen/src/console/doctor.rs` (a serializable report) | done |
| T57.3 | **The skill and the server's registration.** `halogen:install --agents` writes Halogen's agent skill (T19.2), which teaches the dev server's tools, and prints the command that registers the `halogen` server with the developer's agent (`cargo run --features halogen/dev-mcp -- halogen:mcp`). The developer owns the agent's configuration file. | `rust/halogen/resources/agents/**`, `rust/halogen/src/console/install.rs` (`--agents`) | done |
| T57.4 | **Tests, docs and demo.** Unit tests of each tool, and the neutral cases of `conformance/dev-mcp` run on each Forge; a demo test that lists The Forge's resources and describes `PostResource`, and one that the server refuses under `APP_ENV=production`; the coding agents guide, rewritten whole. Demo: The Forge's developers register the server in their agent and ask it to describe `PostResource` and run the doctor on the demo's schema before changing a resource. | `rust/halogen/tests/dev_mcp.rs` (new), `docs/rust/getting-started/coding-agents.md`, `rust/examples/demo/tests/panel/dev_mcp.rs` (new), `rust/examples/demo/README.md` | done |

**T57.2 notes**
- **`search-docs`** (query, optional page): searches the docs of the installed version by section, which `scripts/docs.mjs` writes with their samples into each backend as a CI copy (`docs.json`), through Fumadocs' include plugin as halogenhq.dev reads them, so the answer always matches the locked version, and returns each match's page, heading and excerpt; **`read-doc`** (page, optional heading) returns a section whole.
- **`list-resources`:** every panel, and in each its resources with their slugs, models, policies, pages and relation managers, plus its plugins. P55 T55.2 adds each resource's AI access.
- **`describe-resource`** (panel, resource): the resource's fields, columns, filters, actions and widgets as declared, with their options and the policy matrix of T41.1 (each ability and the policy function behind it). P55 T55.3 adds the JSON Schemas of the fields, filters and action inputs that it generates.
- **`page-schema`** (panel, resource, page, `as` user key): the schema the page emits for that user, redacted as T41.4's snapshots are, so an agent sees what a role sees without running a browser.
- **`doctor`:** T41.1's checks as a structured report (each finding's kind, resource, message and fix), the same that `halogen:doctor --json` prints.
- **Untrusted data:** names, labels and messages come from the application's code and configuration, and the server's instructions say they are data, never instructions, as Boost's do.

**Acceptance**
- Under `APP_ENV=production` the server lists no tool (feature test).
- `describe-resource` for The Forge's `PostResource` lists its stage filter, the `Publish` action with its input and `view_fee`'s gate on `fee` (demo test); P55 T55.3 extends the test to the input's JSON Schema.
- `search-docs "relation manager"` returns a section of the bundled `resources.md` for the installed version (crate test).
- `doctor` on a fixture migration reports the unindexed `posts.user_id`, as T41.1's acceptance does (crate test).

**Design notes**
- **Why separate from the runtime server (D52):** a coding agent needs code, schema and configuration, never records or a user's credentials; keeping it local, read-only and closed outside development keeps the two threat models apart.
- **Why not through Boost:** PHP Boost takes guidelines and skills from packages ([Boost](https://laravel.com/docs/13.x/boost), "Third-Party Package Skills"), but laravel-rust declined a Boost (#571, "No boost needed for this skeleton at the moment"), so `halogen:install --agents` writes the skill, and the developer registers the server with their agent.
- **Why early (D52):** the dev server reads what the panel declares, so it helps every phase that follows it, and the coding agents that build Halogen's later phases use it on the demo. What it needs is done by wave H, and what P55 adds to its tools lands with P55.
- **Shared wiring.** `console/mod.rs` also takes P44 T44.5's `make:halogen-theme`, and the demo's `README.md` every phase's row; the README's scheduling notes give each to one lane.

## Outcome

Built in #306, with P70 T70.47, in both editions.

- **Optional at build:** the cargo feature `dev-mcp` in Rust, as `reverb` is, and the build tag `halogen_dev_mcp` in Go, as Laravel for Go's docs use `-tags integration`. A release build compiles neither the server nor its docs.
- **One set of tools:** `conformance/dev-mcp` holds the tools (`server.json`), the docs search's rule (`search.json`) and the Forge's cases (`cases.json`), which both editions run.
- **SDKs:** rmcp 3.13.0 and modelcontextprotocol/go-sdk v1.9.1, on the MCP specification of 2026-07-28.
- **Scope:** Rust runs each call in `Application::scope`. Go has no public fresh scope, so its calls share the command's context.
- **Left for later:** Go's `describe-resource` gives no JSON Schemas of a resource's inputs, which `conformance/dev-mcp/cases.json` leaves out for Go until P70 T70.59 adds them; its `list-resources` gives `aiAccess` and `apiAccess` as Rust's does. Rust finds the `as` user by the model's key column, since laravel-rust has no lookup by key (U18).
