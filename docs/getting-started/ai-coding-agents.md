---
title: AI Coding Agents
description: Give your coding agent the docs of your version and a way to inspect your panel.
---

## Introduction

A coding agent often knows an older version of a library, or guesses. Halogen gives yours three things to work from:

- The **docs** of your version, as Markdown files in Halogen's :rust[crate]:go[module]:php[package].
- Two **skills**. One tells the agent how Halogen code is written and where those files are. The other upgrades Halogen.
- A **development server**, which searches the docs and lets the agent look at your own panel.

All three help you write code, and none can read your panel's records. To let an AI app work with the records, turn on the [MCP server](../ai-and-api/mcp-server.md) instead.

## Installing the skills

:::rust
Pass `--agents` to the installer:

```sh
laravel halogen:install --agents
```

This writes the skills `halogen` and `upgrading-halogen` to `.agents/skills`, and prints the command that starts the development server. If your agent reads its skills from another directory, link them there.

After you update Halogen, run the command again. If a skill differs from the latest one, the installer keeps yours. To get the latest one, delete the file first.
:::

:::go
Once you have [a panel](installation.md), pass `--agents` to the installer. If the panel isn't in `admin`, add its `--dir` too:

```sh
laravel halogen:install --agents
```

This writes the skills `halogen` and `upgrading-halogen` to `.agents/skills`, and prints the command that starts the development server. If your agent reads its skills from another directory, link them there.

After you update Halogen, run the command again. If a skill differs from the latest one, the installer keeps yours. To get the latest one, delete the file first.
:::

:::php
If your application uses [Laravel Boost](https://laravel.com/docs/boost), it finds the skills in Halogen's package. Run Boost's installer, and choose `halogen/halogen` when it asks about third-party packages:

```sh
php artisan boost:install
```

Boost puts the skills where your agent looks for them, and adds a few lines about Halogen to the agent's guidelines. After you update Halogen, run `php artisan boost:update`.

Without Boost, pass `--agents` to Halogen's installer once you have [a panel](installation.md):

```sh
php artisan halogen:install --agents
```

This writes the skills `halogen-development` and `upgrading-halogen` to `.agents/skills`, and prints the command that starts the development server. If your panel isn't called `admin`, add its ID, as in `halogen:install office --agents`. If your agent reads its skills from another directory, link them there.

The installer never changes a skill that you already have. To get the latest one after an update, delete the file and run the command again.
:::

When your application keeps other skills in `.agents/skills`, the installer ends with this command:php[, unless you have Boost].

### Upgrading with your agent

Ask your agent to upgrade Halogen. The skill `upgrading-halogen` takes it from one minor release to the next: it raises the versions, changes your code as the [upgrade guide](../prologue/upgrade/index.md) says and runs your checks. At the end, it lists what is left for you, such as the files that your team imports and the deployment.

If you have 0.10 or earlier, your release doesn't have the skill, and its installer can't write it. Copy :rust[[SKILL.md](https://github.com/halogenhq/halogen/blob/main/rust/halogen/resources/agents/upgrading-halogen/SKILL.md)]:go[[SKILL.md](https://github.com/halogenhq/halogen/blob/main/go/console/agents/upgrading-halogen/SKILL.md)]:php[[SKILL.md](https://github.com/halogenhq/halogen/blob/main/php/resources/boost/skills/upgrading-halogen/SKILL.md)] to `.agents/skills/upgrading-halogen/` before you ask.

## Finding the docs of your version

:::rust
The crate holds these docs in its `docs` directory. Cargo keeps it at `~/.cargo/registry/src/*/halogen-<version>/docs`, and `Cargo.lock` has the version of `halogen`. If the directory isn't there, run `cargo fetch`.
:::

:::go
The module holds these docs in its `docs` directory. This prints where it is:

```sh
go list -m -f '{{.Dir}}/docs' halogenhq.dev/halogen
```
:::

:::php
The package holds these docs in `vendor/halogen/halogen/docs`.
:::

The samples are in :rust[Rust]:go[Go]:php[PHP] alone, and `README.md` lists every page with its description. An agent that has the skill looks there by itself. For one that doesn't read skills, write the directory in the file that it starts with, such as `AGENTS.md`.

An agent that can only open web pages may read the docs of the latest release. There is :rust[[an index](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms-full.txt)]:go[[an index](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms-full.txt)]:php[[an index](https://halogenhq.dev/llms.mdx/php/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/php/docs/0.x/llms-full.txt)].

## Connecting the development server

The server is called `halogen:mcp`, and it uses the Model Context Protocol, which most coding agents support. It only works when `APP_ENV` is `local` or `testing`.

:::rust
Run it once yourself, so that the first build is done before your agent connects:

```sh
LOG_CHANNEL=stderr cargo run --features halogen/dev-mcp -- halogen:mcp
```

When it waits for input, it works. Stop it with `Ctrl+C`, then add it to your agent. Many agents read a `.mcp.json` file:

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

The `halogen/dev-mcp` feature adds the server to the build. Leave it out when you build for production.
:::

:::go
Run it once yourself, so that the first build is done before your agent connects:

```sh
LOG_CHANNEL=stderr go run -tags halogen_dev_mcp . halogen:mcp
```

When it waits for input, it works. Stop it with `Ctrl+C`, then add it to your agent. Many agents read a `.mcp.json` file:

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

The `halogen_dev_mcp` tag adds the server to the build. Leave it out when you build for production.
:::

:::php
It runs on Laravel's MCP package, which you install for development only:

```sh
composer require --dev laravel/mcp
```

Start the server once yourself to see that it works:

```sh
LOG_CHANNEL=stderr php artisan halogen:mcp
```

When it waits for input, it works. Stop it with `Ctrl+C`, then add it to your agent. Many agents read a `.mcp.json` file:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "halogen": {
      "command": "php",
      "args": ["artisan", "halogen:mcp"],
      "env": { "LOG_CHANNEL": "stderr" }
    }
  }
}
```

In any other environment, Halogen doesn't add the command, even if the package is installed there.
:::

The agent reads the server's standard output, so nothing else may write to it. `LOG_CHANNEL=stderr` keeps your log out of it.

## What your agent can do

Ask in your own words, and the agent chooses the tool. For example, ask who can ship a pending order, or why the staff don't see a column.

| Tool | What it does |
|---|---|
| `search-docs` | Searches the docs of your version. It may look in one page or section only. |
| `read-doc` | Reads a page or one of its sections, with the samples. |
| `list-resources` | Lists your panels with their plugins and resources. |
| `describe-resource` | Describes the form, table, actions and policy of one resource. |
| `page-schema` | Describes the list, Create, Edit or View page for one user, whom the agent names by their key. |
| `doctor` | Runs the [health checks](../production/health-checks.md) on your panels. |

:::php
The tools name a policy's method in snake case. For example, `ProductPolicy::view_any` is your policy's `viewAny` method.
:::

### After a change

:::rust
The server answers for the code that it was built from. After a change, start it again, or call one tool from the shell. This builds your code first:

```sh
npx @modelcontextprotocol/inspector --cli -e LOG_CHANNEL=stderr --method tools/call --tool-name doctor -- cargo run --features halogen/dev-mcp -- halogen:mcp
```

Name another tool with `--tool-name`, and give it a value with `--tool-arg`, as in `--tool-arg panel=admin`.
:::

:::go
The server answers for the code that it was built from. After a change, start it again, or call one tool from the shell. This builds your code first:

```sh
npx @modelcontextprotocol/inspector --cli -e LOG_CHANNEL=stderr --method tools/call --tool-name doctor -- go run -tags halogen_dev_mcp . halogen:mcp
```

Name another tool with `--tool-name`, and give it a value with `--tool-arg`, as in `--tool-arg panel=admin`.
:::

:::php
Each tool reads your panels again, so the agent sees what it changed. The server keeps running.
:::

Ask the agent to run `doctor` and your [tests](../testing/index.md) before it finishes.

## What the server shares

The server describes your panel, and never sends a record. It reads the docs in Halogen's :rust[crate]:go[module]:php[package], so it needs no connection.

`page-schema` checks the policies as the user you name. It doesn't open a record, so it can't tell whether that user may edit one order in particular.

Times, defaults that depend on the user, and values whose name ends in a word such as `password` or `token` are masked. Your labels and help texts are sent as they are, so keep secrets out of them.

No tool changes your application. To check your storage, `doctor` writes an empty file to the panel's disk and deletes it.

## Fixing a problem

- **The agent finds no tools.** Check that `APP_ENV` is `local` or `testing`.
- **The connection fails at once.** Something else writes to standard output. Remove `stdout` from your log channels.
- **The command doesn't exist.** :rust[Check that you pass the `halogen/dev-mcp` feature.]:go[Check that you pass the `halogen_dev_mcp` tag, and that `console.New[models.User]()` is in `Packages`.]:php[Check that `laravel/mcp` is installed, and that `APP_ENV` is `local` or `testing`.]
- **The agent finds a tool that fails.** The error is in your application's log.
