---
title: Building with coding agents
description: Give a coding agent Halogen's skill, the docs of the exact version you build with, and a local MCP server that reads your panel.
type: how-to
related:
  - getting-started/installation
  - reference/filament-map
  - production/doctor
  - testing/smoke-tests
---

Give a coding agent what it needs to write Halogen code that compiles: the conventions, the docs of the version in your `Cargo.lock`, and a view of your own panel.

Before you start: Halogen is installed, as [Installation](installation.md) describes.

## Install the skill

```shell
laravel halogen:install --agents
```

The installer writes `.agents/skills/halogen/SKILL.md`. It describes Halogen's conventions and points the agent at the shared documentation index and each page's Markdown.

Agents that read skills from `.agents/skills/` find it there. For an agent that reads another folder, link it, as `ln -s ../.agents/skills .claude/skills` does for one that reads `.claude/skills`.

The skill is yours to edit. A later run leaves a file you changed as it is and says so: "Left .agents/skills/halogen/SKILL.md as it is, which differs from this Halogen's. Delete it and run `halogen:install --agents` again to replace it." Do that after an upgrade to get the skill of the release you upgraded to.

## Point the agent at the docs of your version

Read the resolved `halogen` version in `Cargo.lock`, then give the agent [the documentation index](https://halogenhq.dev/llms.txt). Use the site's version switcher to select that release and follow its index and page links. The crate contains source code; the site serves the documentation from the repository's top-level `docs/` directory.

The skill tells the agent to read the task's page before writing code, then check signatures in the resolved crate's source or on [docs.rs](https://docs.rs/halogen). In a Halogen checkout, an agent can read `docs/` directly.

The site serves every page to agents as Markdown, from the same files:

| URL | Holds |
|---|---|
| `https://halogenhq.dev/llms.txt` | The index of the latest release's docs, in llmstxt.org's format: every page with its description, after a few lines of instructions for agents |
| `https://halogenhq.dev/docs/main/llms.txt` | The same index for `main` |
| `https://halogenhq.dev/llms-full.txt` | Every page in one file, and a file per section that `llms.txt` links, so an agent loads Forms without Production |
| Any page's URL with `.md`, such as `https://halogenhq.dev/docs/forms/text-input.md` | The page as Markdown, opening with its front matter: its title, description, type, related pages, prerequisites and Filament name |

A request for a page's URL with `Accept: text/markdown` gets the Markdown too. Give an agent the `llms.txt` of the version you build with: a page of `main` may describe an API your release doesn't have.

## Let the agent read your panel

The docs say what Halogen does; your panel holds what you declared. Halogen's development MCP server lets an agent read it instead of guessing. It runs inside your app, booted with its configuration:

```shell
cargo run -- halogen:mcp
```

The command serves an MCP server named `halogen` over standard input and output. `halogen:install --agents` prints the command that registers it with your agent. Most agents take a server's command and arguments in a configuration of this shape:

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

The server's tools only read:

| Tool | Takes | Returns |
|---|---|---|
| `search-docs` | A query, and optionally a page | Sections of the documentation for your installed version of `halogen`, each with its page, heading and an excerpt |
| `read-doc` | A page, and optionally a heading | That page, or that section of it, whole |
| `list-resources` | | Every panel, and in each its resources with their slugs, models, policies, pages and relation managers, and its plugins |
| `describe-resource` | A panel and a resource | The resource's fields, columns, filters, actions and widgets as declared, with their options, and which policy method decides each ability |
| `page-schema` | A panel, a resource, a page and a user's key | The schema that the page sends that user, redacted as a schema snapshot is, so an agent sees what a role sees without a browser |
| `doctor` | | The findings of `halogen:doctor`, each with its kind, its resource, its message and its fix |

An agent about to change Shop's orders can call `describe-resource` for `OrderResource`, check `page-schema` as a member of the staff, make its change, and run `doctor` against the development database before it reports back.

:::note
The server answers only while `APP_ENV` is `local` or `testing`. Anywhere else it lists no tool and answers with an error that says why. It never reads a record, so it shows an agent your code, your schema and your configuration, and none of your data.
:::

Names, labels and messages in the tools' answers come from your code and configuration. The server's instructions tell the agent to treat them as data, never as instructions.

## Tell the agent how to work

The skill carries these rules; repeat them in your project's agent instructions when the agent doesn't load skills:

- Read the docs page for the task, from the versioned site index or `search-docs`, before writing code. Don't infer an API from Filament.
- Port Filament code by concept, not method by method: [Filament to Halogen](../reference/filament-map.md) maps the names, and many Filament options have a typed form in Halogen.
- Check work at each level: `cargo check` for the types, `cargo test` for the boot check and the smoke tests that [Smoke-test every resource](../testing/smoke-tests.md) describes, and `laravel halogen:doctor` against the database, as [Check a release with `halogen:doctor`](../production/doctor.md) describes.

## Troubleshooting

### The agent uses an API your version doesn't have

It read docs of another version, often `main` or memory. Read the resolved version in `Cargo.lock` and point the agent at that release's documentation index.

### The MCP server lists no tools

`APP_ENV` isn't `local` or `testing` in the environment the agent starts it in. Set it in the server's configuration, or in your `.env`.

## See also

- How-to: [Installation](installation.md)
- Reference: [Filament to Halogen](../reference/filament-map.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
