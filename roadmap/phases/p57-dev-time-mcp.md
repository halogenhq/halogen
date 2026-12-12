# P57: Dev-time MCP

- **Status:** todo
- **Effort:** about 7 d (estimate): about 5.5 d for T57.1–T57.4, and 1.5 d for T57.5 once its asks land
- **Source:** `roadmap/research/ai-and-mcp-2026-12-05.md` (section 8); D46, D52

- **Milestone:** M6 (D53, D60), wave Y4
- **Depends on:** P41 (T41.1's `halogen:doctor` report and T41.4's schema snapshots, done in wave H), P19 (T19.2's bundled docs and agent skill, done), P18 (T18.1's plugin registry, which the inventory reads, done). P55 T55.2–T55.3 add each resource's AI access and the JSON Schemas of its inputs to the tools once P55 has landed.
- **Upstream:** U33 (MCP servers, which the framework's maintainers are building in #321). Laravel Boost isn't part of the framework: #571 was closed on 2026-12-06 (U39), so U40's package resources have no target. Nothing gates the phase (D38):
  - **On public APIs:** T57.1 serves the tools on rmcp's stdio transport through Halogen's own `halogen:mcp` command; T57.2's tools, T57.3's skill through `halogen:install --agents`, and T57.4's tests and docs need nothing upstream.
  - **On the framework's MCP once it ships:** T57.5 moves the server onto it, in the first wave after it ships.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-12, D60), in wave Y4 beside P66. It ships experimental at 1.0, outside 1.0's compatibility promise, until T57.5 moves it onto the framework's MCP (U33, D52, D53)
- **Goal:** a coding agent that builds or changes a Halogen panel reads Halogen's docs for the installed version, each resource's declaration, the schema a page emits and the doctor's findings, instead of guessing, through MCP and Laravel Boost. Filament's AI support is a Boost skill and Boost's docs search ([Filament 5.x AI](https://filamentphp.com/docs/5.x/introduction/ai.md)); Halogen adds tools that read the running application's panels.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T57.1 | **The local server.** A local MCP server named `halogen`, which a developer starts with `cargo run -- halogen:mcp`: a console command that serves it over rmcp 3.x's stdio transport (the `server` and `transport-io` features) in the booted application, running each call in `Context::scope(..)` so the panels, models and configuration resolve in rmcp's tasks. Every tool is read-only, and the server lists no tool and answers an error that says why unless `APP_ENV` is `local` or `testing`, as Laravel Boost does. It never reads a record (D52). | `rust/halogen/src/dev_mcp/{mod,server}.rs` (new), `rust/halogen/src/console/{mod,mcp}.rs`, `rust/halogen/Cargo.toml` (`rmcp`) | todo |
| T57.2 | **Tools.** See the notes below. | `rust/halogen/src/dev_mcp/tools/**` (new), `rust/halogen/src/console/doctor.rs` (a serializable report) | todo |
| T57.3 | **The skill and the server's registration.** `halogen:install --agents` writes Halogen's agent skill (T19.2), which teaches the dev server's tools, and prints the command that registers the `halogen` server with the developer's agent (`cargo run -- halogen:mcp`), writing no agent's configuration file, which Boost's installer owns. | `rust/halogen/resources/agents/**`, `rust/halogen/src/console/install.rs` (`--agents`) | todo |
| T57.4 | **Tests, docs and demo.** Crate tests of each tool on a fixture panel; a demo test that lists The Forge's resources and describes `PostResource`, and one that the server refuses under `APP_ENV=production`; the installation guide's coding-agents section, rewritten whole. Demo: The Forge's developers register the server in their agent and ask it to describe `PostResource` and run the doctor on the demo's schema before changing a resource. | `rust/halogen/tests/dev_mcp.rs` (new), `rust/halogen/docs/installation.md`, `rust/examples/demo/tests/panel/dev_mcp.rs` (new), `rust/examples/demo/README.md` | todo |
| T57.5 | **On the framework's MCP (U33).** Runs in the first wave after the framework's MCP ships, before or after 1.0, or within T57.1 if it has shipped when P57 starts (D38); the experimental mark comes off in the release that ships it, with the support policy rewritten whole (D60). The panel's service provider registers the server with the framework's MCP (`servers.local("halogen", ..)`, as #321 proposes; checked against what ships), developers start it with `cargo run -- mcp:start halogen`, the server serves the skill through the framework's skills support if it has one, and `halogen:mcp` and the rmcp stdio code go (D36). `--agents` keeps writing the skill, since the framework has no Boost (U39). The installation guide's coding-agents section is rewritten whole with the move. | `rust/halogen/src/dev_mcp/**`, `rust/halogen/src/console/{mod,mcp,install}.rs`, `rust/halogen/src/panel.rs`, `rust/halogen/resources/agents/**`, `rust/halogen/docs/installation.md`, `docs/shared/support-policy.md` | blocked (U33) |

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
- **Why not through Boost:** PHP Boost takes guidelines and skills from packages ([Boost](https://laravel.com/docs/13.x/boost), "Third-Party Package Skills"), but laravel-rust declined a Boost (#571, "No boost needed for this skeleton at the moment"), so `halogen:install --agents` writes the skill, and the developer registers the server with their agent.
- **Why early (D52):** the dev server reads what the panel declares, so it helps every phase that follows it, and the coding agents that build Halogen's later phases use it on the demo. What it needs is done by wave H, and what P55 adds to its tools lands with P55.
- **Shared wiring.** `console/mod.rs` also takes P44 T44.5's `make:halogen-theme`, and the demo's `README.md` every phase's row; the README's scheduling notes give each to one lane.
