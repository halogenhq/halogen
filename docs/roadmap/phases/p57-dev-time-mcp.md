# P57: Dev-time MCP

- **Status:** todo
- **Effort:** about 6 d (estimate)
- **Source:** `docs/research/ai-and-mcp-2026-12-05.md` (section 8); D46, D52

- **Milestone:** M6
- **Depends on:** P41 (T41.1's `halogen:doctor` report, T41.4's schema snapshots), P19 (T19.2's bundled docs and agent skill), P18 (the plugin registry the inventory reads)
- **Upstream:** U33 (MCP servers), U39 (Laravel Boost), U40 (package resources for Boost). None gates the phase: T57.1 serves the tools on Halogen's own local server through the framework's MCP, or through rmcp's stdio transport if U33 hasn't landed (D38's first case), and T57.3 ships the skill through `halogen:install --agents` until U40 lands.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-05, D52)
- **Goal:** a coding agent that builds or changes a Halogen panel reads Halogen's docs for the installed version, each resource's declaration, the schema a page emits and the doctor's findings, instead of guessing, through MCP and Laravel Boost. Filament's AI support is a Boost skill and Boost's docs search ([Filament 5.x AI](https://filamentphp.com/docs/5.x/introduction/ai.md)); Halogen adds tools that read the running application's panels.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T57.1 | **The local server.** A local MCP server named `halogen`, which the panel's service provider registers with the framework's MCP (`servers.local("halogen", ..)`, U33) and a developer starts with `cargo run -- mcp:start halogen`; until U33 lands, `cargo run -- halogen:mcp` serves the same tools over rmcp's stdio transport. Every tool is read-only, and the server lists no tool and answers an error that says why unless `APP_ENV` is `local` or `testing`, as Laravel Boost does. It never reads a record (D52). | `crates/halogen/src/dev_mcp/{mod,server}.rs` (new), `crates/halogen/src/console/{mod,mcp}.rs` | todo |
| T57.2 | **Tools.** See the notes below. | `crates/halogen/src/dev_mcp/tools/**` (new), `crates/halogen/src/console/doctor.rs` (a serializable report) | todo |
| T57.3 | **The skill and Boost.** Halogen's agent skill (T19.2) and a short guideline become Boost package resources once U40 lets a crate ship them, so `boost:install` writes them beside the framework's; the local server also serves the skill through the framework's skills support (`server.skills(..)`, #321). Until U40 lands, `halogen:install --agents` keeps writing the skill and prints the command that registers the `halogen` server with the developer's agent, writing no agent's configuration file, which Boost's installer owns. | `crates/halogen/resources/agents/**`, `crates/halogen/src/console/install.rs` (`--agents`) | todo |
| T57.4 | **Tests, docs and demo.** Crate tests of each tool on a fixture panel; a demo test that lists The Forge's resources and describes `PostResource`, and one that the server refuses under `APP_ENV=production`; the installation guide's coding-agents section, rewritten whole. Demo: The Forge's developers register the server in their agent and ask it to describe `PostResource` and run the doctor on the demo's schema before changing a resource. | `crates/halogen/tests/dev_mcp.rs` (new), `crates/halogen/docs/installation.md`, `examples/demo/tests/panel/dev_mcp.rs` (new), `examples/demo/README.md` | todo |

**T57.2 notes**
- **`search-docs`** (query, optional page): searches the Markdown docs bundled in the installed `halogen` crate (T19.2's `include = ["/docs"]`) by section, so the answer always matches the locked version, and returns each match's page, heading and excerpt; **`read-doc`** (page, optional heading) returns a section whole.
- **`list-resources`:** every panel, and in each its resources with their slugs, models, policies, pages, relation managers and AI access (P55 T55.2), plus its plugins.
- **`describe-resource`** (panel, resource): the resource's fields, columns, filters, actions and widgets as declared, with their options, the policy matrix of T41.1 (each ability and the policy function behind it) and the JSON Schemas P55 T55.3 generates.
- **`page-schema`** (panel, resource, page, `as` user key): the schema the page emits for that user, redacted as T41.4's snapshots are, so an agent sees what a role sees without running a browser.
- **`doctor`:** T41.1's checks as a structured report (each finding's kind, resource, message and fix), the same that `halogen:doctor --json` prints.
- **Untrusted data:** names, labels and messages come from the application's code and configuration, and the server's instructions say they are data, never instructions, as Boost's do.

**Acceptance**
- Under `APP_ENV=production` the server lists no tool (feature test).
- `describe-resource` for The Forge's `PostResource` lists its stage filter, the `Publish` action with its input schema and `view_fee`'s gate on `fee` (demo test).
- `search-docs "relation manager"` returns a section of the bundled `resources.md` for the installed version (crate test).
- `doctor` on a fixture migration reports the unindexed `posts.user_id`, as T41.1's acceptance does (crate test).

**Design notes**
- **Why separate from the runtime server (D52):** a coding agent needs code, schema and configuration, never records or a user's credentials; keeping it local, read-only and closed outside development keeps the two threat models apart.
- **Why through Boost:** the framework's Boost is where a laravel-rust developer's agent already looks, and PHP Boost already takes guidelines and skills from packages ([Boost](https://laravel.com/docs/13.x/boost), "Third-Party Package Skills"); U40 asks the Rust port for the same.
- **Shared wiring.** `panel.rs`, `install.rs` and the demo's `README.md` also take P54's changes in wave S; the README's scheduling notes give each to one lane.
