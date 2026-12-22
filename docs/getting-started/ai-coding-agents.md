---
title: AI Coding Agents
description: Give a coding agent the installed documentation and let it inspect panel declarations and access decisions locally.
type: how-to
related:
  - getting-started/installation
  - test-and-deploy/doctor
  - test-and-deploy/set-up-tests
  - integrations/mcp-server
---

Use `halogen:mcp` to let a coding agent check a change against your installed version. The [panel MCP server](../integrations/mcp-server.md) serves clients working with records.

## Install the skill

Run the [installer](installation.md#add-the-dependencies-and-command-provider) in the application root.

```sh
laravel halogen:install --agents
```

The installer prints the server command and writes `.agents/skills/halogen/SKILL.md`. Link the directory where your agent looks for skills. The installer keeps edited files. Move your copy aside before reinstalling to compare it with the shipped skill.

## Register the development server

:::rust
Set `APP_ENV=local`. Run the command once from the application root so the initial build finishes before the agent connects.

```sh
LOG_CHANNEL=stderr cargo run --features halogen/dev-mcp -- halogen:mcp
```

Stop it with `Ctrl+C` when it waits for input. For clients that read `.mcp.json`, use this entry. Keep `halogen/dev-mcp` out of deployment builds.

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "cargo",
      "args": ["run", "--features", "halogen/dev-mcp", "--", "halogen:mcp"],
      "env": { "LOG_CHANNEL": "stderr" }
    }
  }
}
```
:::

:::go
Set `APP_ENV=local` and check that `bootstrap/app.go` lists the console package beside your panel. Run the command from the module root.

```sh
LOG_CHANNEL=stderr go run -tags halogen_dev_mcp . halogen:mcp
```

Stop it with `Ctrl+C` when it waits for input. For clients that read `.mcp.json`, use this entry. Omit the build tag in production.

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "go",
      "args": ["run", "-tags", "halogen_dev_mcp", ".", "halogen:mcp"],
      "env": { "LOG_CHANNEL": "stderr" }
    }
  }
}
```
:::

## Inspect a change

Ask the agent to find the shipping rule, check who can ship a pending order and test a selection that also contains a delivered order.

| Tool | Arguments | Result |
|---|---|---|
| `search-docs` | `query`, optional `page` | Up to ten matching sections. Limit the search to a section or page. |
| `read-doc` | `page`, optional `heading` | Markdown with samples, including subsections. |
| `list-resources` | None | Panels, plugins, slugs, models, pages, managers, abilities and API and MCP access. |
| `describe-resource` | `panel`, `resource` | Declared components, actions, widgets, policies and input schemas. |
| `page-schema` | `panel`, `resource`, `page`, `as` | Schema for `index`, `create`, `edit` or `view` as a user identified by key. |
| `doctor` | None | [Findings](../test-and-deploy/doctor.md) for each panel. |

Compare the declaration with `page-schema` for each role. Restart the server after edits, run the [boot and request checks](../test-and-deploy/set-up-tests.md) and inspect the doctor's findings.

## What the server shares

The tools read embedded docs offline. They return declarations without record values. The server loads the user for policy checks and redacts secrets, dates and user-dependent defaults. Treat labels and help text as application data. The doctor's disk check creates and deletes a probe file.

:::go
If an example and your application disagree, check the selected package with `go doc halogenhq.dev/halogen/form.TextInput`. If the command is missing, check the build tag and `console.New[models.User]()` in `Packages`.
:::

Outside `local` and `testing` the server offers no tools. Reserve standard output for MCP. If startup fails, remove `stdout` from log channels and restart with `LOG_CHANNEL=stderr`.

Without the server, use :rust[[the documentation index](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt) or [the full text](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms-full.txt) and check `Cargo.lock`]:go[[the documentation index](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms.txt) or [the full text](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms-full.txt) and check `go list -m halogenhq.dev/halogen`]. The site serves the latest release at `0.x` and development docs at `main`.
