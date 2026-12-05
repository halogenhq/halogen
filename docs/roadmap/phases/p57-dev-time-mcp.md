# P57: Dev-time MCP

- **Status:** todo
- **Effort:** about 7 d (estimate): about 5.5 d for T57.1–T57.4 in wave I, and 1.5 d for T57.5 once its asks land
- **Source:** `docs/research/ai-and-mcp-2026-12-05.md` (section 8); D46, D52

- **Milestone:** M6
- **Depends on:** P41 (T41.1's `halogen:doctor` report and T41.4's schema snapshots, done in wave H), P19 (T19.2's bundled docs and agent skill, done), P18 (T18.1's plugin registry, which the inventory reads, done). It runs in wave I, the first after wave H. P55 T55.2–T55.3 later add each resource's AI access and the JSON Schemas of its inputs to the tools (wave T).
- **Upstream:** U33 (MCP servers: #321 or #595), U39 (Laravel Boost: #571), U40 (package resources for Boost). All three were open on 2026-12-05, and none gates the phase (D38's first case):
  - **Run in wave I on public APIs:** T57.1 serves the tools on rmcp's stdio transport through Halogen's own `halogen:mcp` command; T57.2's tools, T57.3's skill through `halogen:install --agents`, and T57.4's tests and docs need nothing upstream.
  - **Wait for upstream:** T57.5 alone, which moves the server onto the framework's MCP once U33 lands and the skill and guideline into Boost once U39 and U40 land. It runs in the first wave after each lands and doesn't hold the gate.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-05, D52)
- **Goal:** a coding agent that builds or changes a Halogen panel reads Halogen's docs for the installed version, each resource's declaration, the schema a page emits and the doctor's findings, instead of guessing, through MCP and Laravel Boost. Filament's AI support is a Boost skill and Boost's docs search ([Filament 5.x AI](https://filamentphp.com/docs/5.x/introduction/ai.md)); Halogen adds tools that read the running application's panels.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T57.1 | **The local server.** A local MCP server named `halogen`, which a developer starts with `cargo run -- halogen:mcp`: a console command that serves it over rmcp 3.x's stdio transport (the `server` and `transport-io` features) in the booted application, running each call in `Context::scope(..)` so the panels, models and configuration resolve in rmcp's tasks. Every tool is read-only, and the server lists no tool and answers an error that says why unless `APP_ENV` is `local` or `testing`, as Laravel Boost does. It never reads a record (D52). | `crates/halogen/src/dev_mcp/{mod,server}.rs` (new), `crates/halogen/src/console/{mod,mcp}.rs`, `crates/halogen/Cargo.toml` (`rmcp`) | todo |
| T57.2 | **Tools.** See the notes below. | `crates/halogen/src/dev_mcp/tools/**` (new), `crates/halogen/src/console/doctor.rs` (a serializable report) | todo |
| T57.3 | **The skill and the server's registration.** `halogen:install --agents` writes Halogen's agent skill (T19.2), which teaches the dev server's tools, and prints the command that registers the `halogen` server with the developer's agent (`cargo run -- halogen:mcp`), writing no agent's configuration file, which Boost's installer owns. | `crates/halogen/resources/agents/**`, `crates/halogen/src/console/install.rs` (`--agents`) | todo |
| T57.4 | **Tests, docs and demo.** Crate tests of each tool on a fixture panel; a demo test that lists The Forge's resources and describes `PostResource`, and one that the server refuses under `APP_ENV=production`; the installation guide's coding-agents section, rewritten whole. Demo: The Forge's developers register the server in their agent and ask it to describe `PostResource` and run the doctor on the demo's schema before changing a resource. | `crates/halogen/tests/dev_mcp.rs` (new), `crates/halogen/docs/installation.md`, `examples/demo/tests/panel/dev_mcp.rs` (new), `examples/demo/README.md` | todo |
| T57.5 | **On the framework's MCP and Boost (U33, U39, U40).** Waits for upstream and runs in the first wave after each ask lands. Once U33 lands, the panel's service provider registers the server with the framework's MCP (`servers.local("halogen", ..)`), developers start it with `cargo run -- mcp:start halogen`, the server serves the skill through the framework's skills support (`server.skills(..)`), and `halogen:mcp` and the rmcp stdio code go (D36). Once U39 and U40 land, the skill and a short guideline become Boost package resources that `boost:install` writes beside the framework's, and `--agents` stops writing the skill. The installation guide's coding-agents section is rewritten whole with each move. | `crates/halogen/src/dev_mcp/**`, `crates/halogen/src/console/{mod,mcp,install}.rs`, `crates/halogen/src/panel.rs`, `crates/halogen/resources/agents/**`, `crates/halogen/docs/installation.md` | todo |

**T57.2 notes**
- **`search-docs`** (query, optional page): searches the Markdown docs bundled in the installed `halogen` crate (T19.2's `include = ["/docs"]`) by section, so the answer always matches the locked version, and returns each match's page, heading and excerpt; **`read-doc`** (page, optional heading) returns a section whole.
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
- **Why through Boost:** the framework's Boost is where a laravel-rust developer's agent already looks, and PHP Boost already takes guidelines and skills from packages ([Boost](https://laravel.com/docs/13.x/boost), "Third-Party Package Skills"); U40 asks the Rust port for the same.
- **Why early (D52):** the dev server reads what the panel declares, so it helps every phase from wave I on, and the coding agents that build Halogen's later phases use it on the demo. What it needs is done by wave H, and what P55 adds to its tools lands with P55.
- **Shared wiring.** `console/mod.rs` also takes P44 T44.5's `make:halogen-theme`, and the demo's `README.md` every phase's row, in wave I; the README's scheduling notes give each to one lane.
