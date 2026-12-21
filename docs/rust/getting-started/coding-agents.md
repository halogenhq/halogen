---
title: Build with coding agents
description: Give a coding agent the installed skill, the documentation of your Halogen version and a read-only view of your panels.
type: how-to
related:
  - reference/commands
  - reference/filament-map
  - test-and-deploy/doctor
  - test-and-deploy/set-up-tests
prerequisites:
  - getting-started/installation
---

A coding agent works on a panel the way you do: it reads the documentation of the Halogen version that your application resolves, looks at the declarations it is about to change, and runs the checks that prove the change. A skill tells it how, and `halogen:mcp`, a local [MCP](https://modelcontextprotocol.io) server, gives it the rest. Start with an [installed panel](installation.md) and a local environment.

## Install the skill

```shell
laravel halogen:install --agents
```

The installer writes `.agents/skills/halogen/SKILL.md` and prints the command that starts the server. If your agent reads another directory, link the skill from there. It holds how Halogen names things, where each task is documented and how to check a change. Your application's own conventions belong in a file beside it.

The installer keeps a skill that you have edited. For the copy that a new release ships, delete the file and run the installer again.

## Register the development server

Your agent starts the server from the application's root and talks to it over the standard input and output:

```shell
cargo run --features halogen/dev-mcp -- halogen:mcp
```

Add that command to the agent's own configuration under the name `halogen`. An agent that reads `.mcp.json` takes it in this form:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "cargo",
      "args": ["run", "--features", "halogen/dev-mcp", "--", "halogen:mcp"]
    }
  }
}
```

The `dev-mcp` feature holds the server and the documentation it searches. Only this command turns it on, so the application that you build and deploy has neither.

The first start compiles the application with the feature, which can take longer than an agent waits. Run the command once yourself, and stop it with Ctrl+C when it stays silent.

## Let the agent read the documentation

`search-docs` and `read-doc` answer from the pages that ship inside your installed version, with their code, so the agent reads no method that your release lacks. They need no network.

| Tool | Takes | Answers |
|---|---|---|
| `search-docs` | `query`, and `page` to search one page or section | At most ten sections, the best match first, each with its page, heading and an excerpt |
| `read-doc` | `page`, and `heading` for one section | The page or the section as Markdown |

An agent without the server reads the same pages on the site. [The Rust docs' index](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt) lists each page with its description and its Markdown URL, and [`llms-full.txt`](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms-full.txt) holds all the Rust pages in one file. The site serves the latest release as `0.x` and the main branch as `main`, so compare with the version of `halogen` in `Cargo.lock`.

## Let the agent inspect the panels

Four tools read the application as it runs, so the agent sees what the builders and plugins made of your code:

| Tool | Takes | Answers |
|---|---|---|
| `list-resources` | Nothing | Each panel with its plugins and resources: the resource's model, pages, relation managers, the policy method behind each ability, and what its HTTP API and MCP server open |
| `describe-resource` | `panel`, `resource` | The resource as its code declares it: the form, table and infolist, the pages' header actions, the widgets, the policy method behind each guarded field, column and entry, and the JSON Schemas of what its forms, filters and actions accept |
| `page-schema` | `panel`, `resource`, `page`, `as` | What one page sends to the user whose key is `as`, after the policies |
| `doctor` | Nothing | The findings of [`halogen:doctor`](../../test-and-deploy/doctor.md) for each panel |

`page` is `index`, `create`, `edit` or `view`. Compare `describe-resource` with `page-schema` to see what a policy hides from a role: ask for the Orders list as an admin, then as a staff member.

The server answers for the code that it was built from. After a change to the panels, the agent has to start it again.

## Know what the server shares

- **No records.** No tool reads a record's values. `page-schema` loads the user that you name, to ask the policies, and answers with the page's declaration alone.
- **No secrets.** Dates, secret values and the defaults that come from a user are redacted, and an error's text goes to the application's log instead of to the agent.
- **No changes.** Each tool is marked read-only. The doctor writes an empty file to the panel's files disk and deletes it, to check that it can.
- **No production.** Where `APP_ENV` isn't `local` or `testing`, the server lists no tool and says why.

Labels, help texts and messages come from your application. The server tells the agent to read them as data, never as instructions.

## Give the agent a task it can check

Name the result that the panel's user sees, the resource and the cases that must be refused. For a shipping change, say which order states may ship, who may ship them, and what happens to a selection that mixes orders that can and can't ship.

Ask the agent to read the guide of the feature and describe the resource first, then to report what it changed and which checks it ran. The compiler checks types, the [boot test](../../test-and-deploy/set-up-tests.md#smoke-tests) checks what the panel registers, resource tests check requests, and the doctor checks the database. A build that succeeds doesn't prove the whole workflow.

## Troubleshooting

### The agent suggests a method that doesn't exist

Ask it to find the method with `search-docs`, then compare with the crate's source or its [API reference](https://docs.rs/halogen). The [Filament map](../reference/filament-map.md) translates a Filament name, which changing a PHP method's case doesn't.

### The agent sees no tools

Run the server's command yourself from the application's root. A compile error, a panel that doesn't boot and a missing configuration value show there. When it starts and stays silent, check `APP_ENV`: the agent shows why a closed server has no tools as the server's instructions.

### The server refuses to start

```text
`halogen:mcp` answers on the standard output, where the application writes its log: start it with `LOG_CHANNEL=stderr`
```

The standard output belongs to the protocol. Set `LOG_CHANNEL` to `stderr` in `.env`, or in the `env` of the agent's configuration for this command alone.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
- How-to: [Serve an MCP server](../../integrations/mcp-server.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
