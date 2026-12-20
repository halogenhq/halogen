---
title: Build with coding agents
description: Connect a coding agent to the Go application's local MCP server to read matching docs and inspect resource declarations and policies.
type: how-to
related:
  - reference/commands
  - reference/optional-features
  - deployment/doctor
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
---

Give your agent the documentation that ships with your [installed panel](installation.md) and a way to inspect the running application. The local `halogen:mcp` command uses the [Go MCP SDK](https://pkg.go.dev/github.com/modelcontextprotocol/go-sdk/mcp) over standard input and output. It opens no HTTP route and needs no panel access token.

## Install the skill

From the application root, run the installer against your existing panel.

```shell
laravel halogen:install --agents
```

The installer writes `.agents/skills/halogen/SKILL.md` beside the Laravel Go skills and prints the server command. Link that directory where your agent looks for skills. Keep project conventions in your own instructions. The installer preserves an existing skill, so move your edits aside before installing another copy.

## Register the development server

Set `APP_ENV=local` for development. Check that [the command provider](installation.md#add-the-dependencies-and-command-provider) is in `Packages` in `bootstrap/app.go` alongside the panels. Start the server once to allow time for compilation.

```shell
go run -tags halogen_dev_mcp . halogen:mcp
```

The server waits for the client to send a message. Stop this first run with `Ctrl+C`. Have your agent start the same command in the application root. For a client that reads `.mcp.json`, use this entry.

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

Keep the build tag off the deployment command. It includes the development tools and embedded documentation. The [panel's MCP server](../integrations/mcp-server.md) has separate registration and access rules.

## Let the agent read the documentation

Ask the agent to look up a method before editing the resource. Both tools work offline.

| Tool | Arguments | Result |
|---|---|---|
| `search-docs` | `query` and optionally `page` | Up to ten matching sections with paths, headings and excerpts. Set `page` to `forms` or `forms/text-input` to narrow the search. |
| `read-doc` | `page` and optionally `heading` | Markdown with the Shop samples. Pass a heading from the search to include that section and its subsections. |

Without MCP, use the [Go documentation index](https://halogenhq.dev/llms.mdx/go/docs/main/llms.txt) or [all the Go pages in one file](https://halogenhq.dev/llms.mdx/go/docs/main/llms-full.txt). Those files follow `main`. Check the installed version with `go list -m halogenhq.dev/halogen`.

## Let the agent inspect the panels

| Tool | Arguments | Result |
|---|---|---|
| `list-resources` | None | Panels, plugins, resource slugs, models, pages, relation managers, policies and exposure through the HTTP API and MCP |
| `describe-resource` | `panel`, `resource` | The declared form, table, infolist, header actions, widgets and policy functions |
| `page-schema` | `panel`, `resource`, `page`, `as` | The schema and header actions for the user whose key you pass as a string |
| `doctor` | None | [Inspection findings](../deployment/doctor.md) for each panel |

Use the panel ID and resource slug from `list-resources`. Choose a declared page from `index`, `create`, `edit` and `view`. For example, compare the Orders list for two local users by changing `as`. A tenant panel uses each user's default tenant.

## Know what the server shares

The tools return declarations without record values. `page-schema` looks up the user and checks panel entry. It checks list and create access for those pages. It takes no record key, so test permission to edit a particular order with a request.

Halogen redacts secrets, dates and user-dependent defaults. Treat labels and help text as application data. The tools advertise read-only access. The doctor's disk check writes and deletes a probe file. Outside `local` and `testing`, the server lists no tools and explains why in its instructions.

## Give the agent a task it can check

For Shop's shipping action, ask the agent to find the policy, identify which orders can ship and test a selection that mixes open and shipped orders. Specify what should happen to each order.

After changing code, restart the server so it loads the changed declarations. Run the [panel boot test](../testing/smoke-tests.md#check-that-the-panel-boots), check the affected requests and ask for the doctor's findings.

## Troubleshooting

### The agent suggests a method that doesn't exist

Compare `search-docs` with the installed type, for example `go doc halogenhq.dev/halogen/form.TextInput`. Check that the agent runs in the module that owns the panel.

### The agent sees no tools

An unknown command usually means the build lacks `halogen_dev_mcp` or `Packages` lacks `console.New[models.User]()`. Run the command directly to see startup errors. If it starts, check the environment it inherited from the client.

### The server refuses to start

```text
`halogen:mcp` answers on the standard output, where the application writes its log: start it with `LOG_CHANNEL=stderr`
```

Reserve standard output for MCP messages. Remove `stdout` from the configured log channels and restart the command with `LOG_CHANNEL=stderr`.

## See also

- [Console commands](../reference/commands.md) lists the installer flags.
- [Optional capabilities](../reference/optional-features.md) explains build tags.
- [Smoke-test every resource](../testing/smoke-tests.md) covers page requests.
