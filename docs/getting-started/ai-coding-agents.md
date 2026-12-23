---
title: AI Coding Agents
description: Give your coding agent the docs of your version and a way to inspect your panel.
type: how-to
related:
  - getting-started/installation
  - ai-and-api/mcp-server
  - production/health-checks
  - testing/index
---

## Introduction

A coding agent often knows an older version of a library, or guesses. Halogen gives it two things to work from:

- A **skill**, which tells the agent how Halogen code is written.
- A **development server**, which lets it read the docs of your version and look at your own panel.

Both are for you while you write code. :rust[If you want an AI client to work with your panel's records, see the [MCP server](../ai-and-api/mcp-server.md) instead.]:go[If you want an AI client to work with your panel's records, see the [MCP server](../ai-and-api/mcp-server.md) instead.]:php[Neither gives an AI client your panel's records.]

## Installing the skill

:::rust
Pass `--agents` to the installer:

```sh
laravel halogen:install --agents
```

This writes `.agents/skills/halogen/SKILL.md`, and prints the command that starts the development server. If your agent reads its skills from another directory, link the skill there.

After you update Halogen, run the command again. If you have edited the skill, the installer keeps your version. To get the latest one, delete the file first.
:::

:::go
Once you have [a panel](installation.md), pass `--agents` to the installer. If the panel isn't in `admin`, add its `--dir` too:

```sh
laravel halogen:install --agents
```

This writes `.agents/skills/halogen/SKILL.md`, and prints the command that starts the development server. If your agent reads its skills from another directory, link the skill there.

After you update Halogen, run the command again. If you have edited the skill, the installer keeps your version. To get the latest one, delete the file first.
:::

:::php
If your application uses [Laravel Boost](https://laravel.com/docs/boost), it finds the skill in Halogen's package. Run Boost's installer, and choose `halogen/halogen` when it asks about third-party packages:

```sh
php artisan boost:install
```

Boost puts the skill where your agent looks for it, and adds a few lines about Halogen to the agent's guidelines. After you update Halogen, run `php artisan boost:update`.

Without Boost, pass `--agents` to Halogen's installer once you have [a panel](installation.md):

```sh
php artisan halogen:install --agents
```

This writes `.agents/skills/halogen-development/SKILL.md`, and prints the command that starts the development server. If your panel isn't called `admin`, add its ID, as in `halogen:install office --agents`. If your agent reads its skills from another directory, link the skill there.

The installer never changes a skill that you already have. To get the latest one after an update, delete the file and run the command again.
:::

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

The agent and the server talk through standard output, so nothing else may write to it. That is why `LOG_CHANNEL` is `stderr` here.

## What your agent can do

You ask in your own words, and the agent chooses the tool. For example, you may ask it who can ship a pending order, or why a column is missing for the staff.

| Tool | What it does |
|---|---|
| `search-docs` | Searches the docs of your version. It may look in one page or section only. |
| `read-doc` | Reads a page or one of its sections, with the samples. |
| `list-resources` | Lists your panels with their plugins and resources. |
| `describe-resource` | Describes the form, table, actions and policy of one resource. |
| `page-schema` | Describes the list, Create, Edit or View page for one user, whom the agent names by their key. |

:::rust
A sixth tool, `doctor`, runs the [health checks](../production/health-checks.md) on your panels.
:::

:::go
A sixth tool, `doctor`, runs the [health checks](../production/health-checks.md) on your panels.
:::

:::php
The tools name a policy's method in snake case. For example, `ProductPolicy::view_any` is your policy's `viewAny` method.
:::

After the agent changes your code, the server has to start again before it sees the change. Ask the agent to run :rust[`doctor` and your [tests](../testing/index.md)]:go[`doctor` and your [tests](../testing/index.md)]:php[your [tests](../testing/index.md)] before it finishes.

## What the server shares

The server describes your panel, and never sends a record. The docs are part of :rust[your build]:go[your build]:php[Halogen's package], so it reads them without a connection.

`page-schema` checks the policies as the user you name. It doesn't open a record, so it can't tell whether that user may edit one order in particular.

Times, defaults that depend on the user, and values whose name ends in a word such as `password` or `token` are masked. Your labels and help texts are sent as they are, so keep secrets out of them.

No tool changes your application. :rust[To check your storage, `doctor` writes an empty file to the panel's disk and deletes it.]:go[To check your storage, `doctor` writes an empty file to the panel's disk and deletes it.]

## Fixing a problem

- **The agent finds no tools.** Check that `APP_ENV` is `local` or `testing`.
- **The connection fails at once.** Something else writes to standard output. Remove `stdout` from your log channels.
- **The command doesn't exist.** :rust[Check that you pass the `halogen/dev-mcp` feature.]:go[Check that you pass the `halogen_dev_mcp` tag, and that `console.New[models.User]()` is in `Packages`.]:php[Check that `laravel/mcp` is installed, and that `APP_ENV` is `local` or `testing`.]
- **The agent finds a tool that fails.** The error is in your application's log.

## Working without the server

An agent that can open web pages may read these docs as plain text. There is :rust[[an index](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms-full.txt)]:go[[an index](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/go/docs/0.x/llms-full.txt)]:php[[an index](https://halogenhq.dev/llms.mdx/php/docs/0.x/llms.txt) and [the full text](https://halogenhq.dev/llms.mdx/php/docs/0.x/llms-full.txt)].

These pages describe the latest release. Tell the agent which version you use, which you find :rust[in `Cargo.lock`]:go[with `go list -m halogenhq.dev/halogen`]:php[with `composer show halogen/halogen`].
