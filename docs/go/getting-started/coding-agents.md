---
title: Build with coding agents
description: Connect a coding agent to the Go application's local MCP server to read matching docs and inspect resource declarations and policies.
type: how-to
related:
  - reference/commands
  - reference/optional-features
  - test-and-deploy/doctor
  - test-and-deploy/set-up-tests
prerequisites:
  - getting-started/installation
---

Connect your agent to `halogen:mcp` to inspect your [installed panel](installation.md) and search its bundled documentation. The local command uses the [Go MCP SDK](https://pkg.go.dev/github.com/modelcontextprotocol/go-sdk/mcp) over standard input and output. It needs no HTTP route or panel token.

## Install the skill

Run the installer in the application root.

```shell
laravel halogen:install --agents
```

The command prints the server command and writes `.agents/skills/halogen/SKILL.md` alongside Laravel Go's skills. Link the directory where your agent expects skills. Keep project conventions separately. Move an edited skill aside before reinstalling because the installer preserves existing files.

## Register the development server

Set `APP_ENV=local`. Confirm that `Packages` in `bootstrap/app.go` includes the [command provider](installation.md#add-the-dependencies-and-command-provider) alongside the panels. Run the command once to let Go compile it.

```shell
go run -tags halogen_dev_mcp . halogen:mcp
```

Stop it with `Ctrl+C` when it waits for client input. Configure the agent to start it in the application root. For clients that use `.mcp.json`, add this entry.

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

The build tag includes development tools and embedded documentation. Omit it from production builds. The [panel MCP server](../../integrations/mcp-server.md) has its own registration and access rules.

## Let the agent read the documentation

Ask the agent to check method names before editing a resource. Both lookups work offline.

| Tool | Arguments | Result |
|---|---|---|
| `search-docs` | `query` and optionally `page` | Up to ten matching sections with paths, headings and excerpts. Set `page` to `forms` or `forms/text-input` to narrow the search. |
| `read-doc` | `page` and optionally `heading` | Markdown with the Shop samples. Pass a heading from the search to include that section and its subsections. |

Without MCP, check `go list -m halogenhq.dev/halogen`. For the latest release, use the [Go index](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms.txt) or [all the Go pages in one file](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms-full.txt). Use `main` in place of `0.x` for development builds from that branch.

## Let the agent inspect the panels

| Tool | Arguments | Result |
|---|---|---|
| `list-resources` | None | Panels, plugins, resource slugs, models, pages, relation managers, policies and exposure through the HTTP API and MCP |
| `describe-resource` | `panel`, `resource` | The declared form, table, infolist, header actions, widgets and policy functions |
| `page-schema` | `panel`, `resource`, `page`, `as` | The schema and header actions for the user whose key you pass as a string |
| `doctor` | None | [Inspection findings](../../test-and-deploy/doctor.md) for each panel |

Take the panel ID and resource slug from `list-resources`. Pick a declared `index`, `create`, `edit` or `view` page. Change `as` to compare the Orders list for two local users. Tenant panels use each user's default tenant.

## Know what the server shares

The tools show declarations without record values. `page-schema` looks up the user and checks admission plus list or create access where applicable. It takes no record key. Test permission to edit a particular order with a request.

Halogen redacts secrets, dates and user-dependent defaults. Treat help and labels as data. The tools advertise read-only access, though the doctor's disk check creates and deletes a probe file. Outside `local` and `testing`, the server explains the restriction and advertises no tools.

## Give the agent a task it can check

For Shop's shipping action, ask the agent to trace the policy and determine which orders can ship. Give the expected outcome for each order in a mixed selection of open and shipped orders and request a test.

Restart the server after edits to reload declarations. Run the [panel boot test](../../test-and-deploy/set-up-tests.md#smoke-tests), exercise affected requests and review the doctor's findings.

## Troubleshooting

### The agent suggests a method that doesn't exist

Confirm that the agent runs in the panel's module. Compare `search-docs` results with the installed signature using `go doc halogenhq.dev/halogen/form.TextInput`.

### The agent sees no tools

Run the command directly. If it's unknown, check `halogen_dev_mcp` and `console.New[models.User]()` in `Packages`. If startup succeeds, inspect the environment inherited from the client.

### The server refuses to start

```text
`halogen:mcp` answers on the standard output, where the application writes its log: start it with `LOG_CHANNEL=stderr`
```

Keep standard output for MCP. Remove `stdout` from log channels and restart with `LOG_CHANNEL=stderr`.

## See also

- [Console commands](../reference/commands.md) lists the installer flags.
- [Optional capabilities](../reference/optional-features.md) explains build tags.
- [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests) covers page requests.
