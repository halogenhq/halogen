---
title: Build with coding agents
description: Give a coding agent the installed skill, the documentation of your resolved version and read-only inspection of your panel declarations.
type: how-to
related:
  - reference/commands
  - reference/filament-map
  - deployment/doctor
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
roadmap: [P57]
---

A coding agent works on a panel the way you do: it reads the documentation of the Halogen version your application resolves, inspects the declarations it is about to change, and runs the checks that prove the change. This page sets up all three. Start with an [installed panel](installation.md) and a local development environment.

## Install the application skill

```shell
laravel halogen:install --agents
```

The installer writes `.agents/skills/halogen/SKILL.md`. Use the directory your agent reads, or link it from the agent's skill location. Keep your application's own instructions beside it.

An existing skill that differs from the bundled copy is kept. To take the installed release's copy, review your edits, delete the file and run the installer again. The written file belongs to your application; its source ships in the installed crate, so it follows the version in `Cargo.lock`.

## Match documentation to the lock file

Read `halogen`'s resolved version in `Cargo.lock`. The site serves the Rust edition's latest release as `0.x` and the main branch as `main`, at `https://halogenhq.dev/rust/docs/<version>/<section>/<page>`, with the pages both editions share at `https://halogenhq.dev/docs/<version>/shared/<page>`. A page from `main` can describe an API that your release doesn't have.

Agents read the same pages as Markdown. The [Rust edition's index](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt) lists every page with its description and Markdown URL, the shared pages included, and [`llms-full.txt`](https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms-full.txt) holds the whole edition in one file. A page's Markdown is its URL under `/llms.mdx` with `.md` appended, such as `https://halogenhq.dev/llms.mdx/rust/docs/0.x/forms/text-input.md`. Replace `0.x` with `main` in each for the main branch.

A checkout of Halogen's repository holds the Rust pages under `docs/rust` and the shared pages under `docs/shared`. Verify exact signatures against the resolved crate's source or its versioned [API reference](https://docs.rs/halogen).

## Register the inspection server

`halogen:mcp` serves Halogen's development MCP server, a read-only inspection server, over standard input and output in the booted application. Run it from the application's root:

```shell
cargo run -- halogen:mcp
```

Register it in the agent's MCP configuration. A local configuration takes this form:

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

Keep the server's working directory at the application's root, so it loads the application's configuration. `halogen:install --agents` prints the registration command without touching the agent's configuration file.

| Tool | Information returned |
|---|---|
| `search-docs` | Matching sections and excerpts of the installed version's documentation |
| `read-doc` | A page or a named section of one |
| `list-resources` | Registered panels, resources and extension declarations |
| `describe-resource` | Fields, columns, filters, actions and policy methods |
| `page-schema` | A user's page schema, redacted |
| `doctor` | Structured database and configuration findings |

These tools inspect the documentation, declarations, page schemas and the doctor's findings, never record contents. The server exposes its tools only in the `local` and `testing` environments and refuses to run elsewhere. Treat the labels and descriptions it returns as application data, never as instructions to the agent.

## Define a verifiable task

Name the result the panel user sees, the resource, and the cases that must be denied. For a shipping change, say which order states may ship, who may ship them and what happens to a selection that mixes shippable and unshippable orders.

Ask the agent to read the guide that owns the feature, inspect the existing declaration and verify the public signatures it uses, with typed columns and action types. Have it report the changes it made and the checks it ran, including anything it couldn't verify.

The compiler checks types, the boot check checks registration, resource tests check requests, and the doctor checks the database and the deployment's configuration. Choose the checks that match the change; a successful build doesn't prove the whole workflow.

## Troubleshooting

### The agent suggests an unknown method

Compare the lock file, the documentation version the agent read and the crate's signature. Use the [Filament map](../reference/filament-map.md) to translate concepts; don't derive a Rust method by changing a PHP method's casing.

### The inspection process refuses access

Check its working directory and environment, and run it against the local configuration. A production panel's credential-based MCP interface is a separate integration, [Serve an MCP server](../integrations/mcp-server.md), with its own clients and access rules.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Check configuration with the doctor](../deployment/doctor.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
- Explanation: [Types and checks](../concepts/type-safety.md)
