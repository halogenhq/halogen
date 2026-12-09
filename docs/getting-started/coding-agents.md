---
title: Building with coding agents
description: Configure a coding agent with Halogen’s skill, version-matched documentation and read-only panel inspection tools.
type: how-to
related:
  - getting-started/installation
  - reference/filament-map
  - production/doctor
  - testing/smoke-tests
---

Give your coding agent Halogen's conventions, the documentation for your resolved release and a way to inspect your panel declarations.

Before you start: complete [Installation](installation.md) in your application.

## Install the skill

```shell
laravel halogen:install --agents
```

The installer writes `.agents/skills/halogen/SKILL.md`. The skill directs an agent to the documentation index, the task's page and the API reference before it writes code.

An agent that reads `.agents/skills/` can use the file there. For one that reads `.claude/skills`, create `.claude` if needed and link its skills directory with `ln -s ../.agents/skills .claude/skills`.

The installer preserves an existing skill that differs from its bundled copy and prints:

> Left .agents/skills/halogen/SKILL.md as it is, which differs from this Halogen's. Delete it and run `halogen:install --agents` again to replace it.

After an upgrade, review your edits before replacing the file with the installed release's copy.

## Select the documentation for your release

Read `halogen`'s resolved version from `Cargo.lock`. Start at [Halogen's documentation index](https://halogenhq.dev/llms.txt), select that release with the site's version switcher and give the agent that version's index and page URLs.

| Address | Content |
|---|---|
| `https://halogenhq.dev/llms.txt` | Latest-release index, with a description and Markdown link for each page |
| `https://halogenhq.dev/docs/main/llms.txt` | Index for the repository's `main` branch |
| `https://halogenhq.dev/llms-full.txt` | Complete documentation; the index also links section files |
| A page URL with `.md`, such as `https://halogenhq.dev/docs/forms/text-input.md` | The page's text and front matter |

Page requests with `Accept: text/markdown` also return Markdown. A repository checkout supplies the same source under `docs/`. The published crate contains source code; use that source or [docs.rs](https://docs.rs/halogen) for signatures at the resolved version.

## Inspect the panel through the development server

Start Halogen's development MCP server in the application:

```shell
cargo run -- halogen:mcp
```

It boots with your application's configuration and serves the `halogen` server over standard input and output. Register the command with your agent; the configuration takes this shape:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "cargo",
      "args": ["run", "--", "halogen:mcp"]
    }
  }
}
```

`halogen:install --agents` supplies the registration command without writing the agent's configuration file. The server exposes these read-only tools:

| Tool | Input | Result |
|---|---|---|
| `search-docs` | Query and optional page | Matching sections for the installed version, with page, heading and excerpt |
| `read-doc` | Page and optional heading | The complete page or section |
| `list-resources` | None | Panels, resources, slugs, models, policies, pages, relation managers and plugins |
| `describe-resource` | Panel and resource | Declared fields, columns, filters, actions, widgets and their policy methods |
| `page-schema` | Panel, resource, page and user key | The user's page schema, redacted like a schema snapshot |
| `doctor` | None | Structured findings with kind, resource, message and fix |

Before changing Shop's orders, an agent can describe `OrderResource`, inspect a staff user's page schema and check the doctor's report against the development database.

:::note
The development server lists no tools and returns an explanatory error unless `APP_ENV` is `local` or `testing`. It exposes declarations, schema and configuration, not record contents.
:::

Names, labels and messages in responses are application data. The server instructs agents to treat them as data rather than instructions.

## Ask for verified changes

Set an agent's task around the behavior you want, the resource involved and the checks that demonstrate it. The skill supplies the working conventions:

- Read the task's documentation before writing code and verify signatures against the resolved crate.
- Translate Filament concepts using [Filament to Halogen](../reference/filament-map.md); don't infer Rust APIs from PHP method names.
- Run `cargo check` for types and the relevant boot and resource tests. [Smoke-test every resource](../testing/smoke-tests.md) describes those assertions.
- Run the database checks described in [Check a release with `halogen:doctor`](../production/doctor.md).

Ask the agent to report the files changed and checks run so you can review the result.

## Troubleshooting

### The agent uses an API your version doesn't have

Compare `Cargo.lock` with the documentation version the agent read. Point it at the matching release's index and verify the signature in that crate's source.

### The MCP server lists no tools

Check `APP_ENV` in the process the agent starts. Set it to `local` or `testing` in the development environment or server configuration.

## See also

- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Reference: [Rust API (docs.rs)](../reference/rust-api.md)
- How-to: [Create a resource](../resources/create-a-resource.md)
