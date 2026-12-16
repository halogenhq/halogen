---
title: Build with coding agents
description: Give a coding agent the installed skill, the documentation of your Halogen version and a read-only view of your panels.
type: how-to
related:
  - reference/commands
  - reference/optional-features
  - deployment/doctor
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
---

A coding agent works on a panel the way you do. It reads the documentation of the Halogen version that your application resolves, looks at the declarations it's about to change, and runs the checks that prove the change. A skill tells it how, and `halogen:mcp`, a local [MCP](https://modelcontextprotocol.io) server, gives it the rest. Start with an [installed panel](installation.md) and a local environment.

## Install the skill

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react --agents
```

The installer writes `.agents/skills/halogen/SKILL.md` and prints the command that starts the server. The skill sits beside the skills of Laravel for Go's application skeleton, such as `writing-laravel-go-apps`, which cover the framework. If your agent reads another directory, link the skill from there. It holds how Halogen names things, where each task is documented and how to check a change. Your application's own conventions belong in a file beside it.

The installer keeps your panel, and a skill that you've edited. For the copy that a newer Halogen ships, delete the file and run the installer again.

## Register the development server

Your agent starts the server from the application's root and talks to it over the standard input and output:

```shell
go run -tags halogen_dev_mcp . halogen:mcp
```

Add that command to the agent's configuration under the name `halogen`. An agent that reads `.mcp.json` takes it in this form:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "go",
      "args": ["run", "-tags", "halogen_dev_mcp", ".", "halogen:mcp"]
    }
  }
}
```

The `halogen_dev_mcp` build tag compiles the server and the documentation it searches. Only this command sets it, so the binary that you build and deploy holds neither. `console.New`, which [the installation](installation.md#add-the-dependencies-and-command-provider) lists in `Packages`, registers the command. The server shows every panel listed beside it.

The first start compiles the application with the tag, which can take longer than an agent waits. Run the command once yourself, and stop it with Ctrl+C once it stays silent.

## Let the agent read the documentation

`search-docs` and `read-doc` answer from the pages that ship inside your installed version, with their code, so the agent reads no method that your version lacks. They need no network.

| Tool | Takes | Answers |
|---|---|---|
| `search-docs` | `query`, and `page` to search one page or the pages of a section | At most ten sections, the best match first, each with its page, heading and an excerpt |
| `read-doc` | `page`, and `heading` for one section | The page, or the section with the sections under it, as Markdown |

An agent without the server reads the same pages on the site. [The Go edition's index](https://halogenhq.dev/llms.mdx/go/docs/main/llms.txt) lists each page with its description and its Markdown URL. [`llms-full.txt`](https://halogenhq.dev/llms.mdx/go/docs/main/llms-full.txt) holds the whole edition in one file. Those pages follow the `main` branch, so compare them with the version that `go list -m halogenhq.dev/halogen` prints.

## Let the agent inspect the panels

Four tools read the application as it runs, so the agent sees what the builders and plugins made of your code:

| Tool | Takes | Answers |
|---|---|---|
| `list-resources` | Nothing | Each panel with its plugins and resources: the resource's model, pages, relation managers, the policy function behind each ability, and what its [HTTP API](../integrations/http-api.md) and [MCP server](../integrations/mcp-server.md) open |
| `describe-resource` | `panel`, `resource` | The resource as its code declares it: the form, table and infolist, the pages' header actions, the widgets, and the policy function behind each field, column and entry that only some users see or change |
| `page-schema` | `panel`, `resource`, `page`, `as` | What one page sends to the user whose key is `as`, after the panel's and the resource's policies |
| `doctor` | Nothing | The findings of [`halogen:doctor`](../deployment/doctor.md) for each panel |

`page` is `index`, `create`, `edit` or `view`. In a panel with tenants, `page-schema` reads the page under the user's default tenant. Compare `describe-resource` with `page-schema` to see what a policy hides from a role: ask for the Orders list as an admin, then as a staff member.

The server answers for the code that it was built from. After a change to the panels, the agent starts it again.

## Know what the server shares

- **No records.** No tool reads a record's values. `page-schema` loads the user that you name, to ask the policies, and answers with the page's declaration alone, its labels in the panel's locale.
- **No secrets.** Dates, secret values and the defaults that come from the user are redacted, and an error's text goes to the application's log rather than to the agent.
- **No changes.** Each tool is marked read-only. The doctor writes an empty file to the panel's files disk and deletes it, to check that it can.
- **No production.** Where `APP_ENV` isn't `local` or `testing`, the server lists no tool and says why.

Labels, help texts and messages come from your application. The server tells the agent to read them as data, never as instructions.

## Give the agent a task it can check

Name the result that the panel's user sees, the resource and the cases that must be refused. For a shipping change, say which order states may ship, who may ship them, and what happens to a selection that mixes orders that can and can't ship.

Ask the agent to read the feature's guide and describe the resource first, then to report what it changed and which checks it ran. The compiler checks types, and the [boot test](../testing/smoke-tests.md#check-that-the-panel-boots) checks what the panel registers. Resource tests check requests, and the doctor checks the database. A build that succeeds doesn't prove the whole workflow.

## Troubleshooting

### The agent suggests a method that doesn't exist

Ask it to find the method with `search-docs`, then compare with `go doc halogenhq.dev/halogen/form.TextInput`, which reads the version that your `go.mod` resolves. Changing the case of a PHP or a Rust method doesn't give Go's.

### The agent sees no tools

Run the server's command yourself from the application's root. A compile error, a panel that doesn't boot and a missing configuration value show there. An unknown command means that the build lacks the tag, or that `Packages` in `bootstrap/app.go` doesn't list `console.New`. When the server starts and stays silent, check `APP_ENV`: a closed server gives the agent its reason as the server's instructions.

### The server refuses to start

```text
`halogen:mcp` answers on the standard output, where the application writes its log: start it with `LOG_CHANNEL=stderr`
```

The standard output belongs to the protocol. Set `LOG_CHANNEL` to `stderr` in `.env`, or in the `env` of the agent's configuration for this command alone.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Reference: [Optional capabilities](../reference/optional-features.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
