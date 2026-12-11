---
title: Build with coding agents
description: Give a coding agent the installed skill, matching documentation and read-only inspection of your panel declarations.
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

Configure a coding agent to read the application's resolved Halogen documentation and inspect declarations before changing them. Start with an [installed panel](installation.md) and a local development environment.

## Install the application skill

```shell
laravel halogen:install --agents
```


The installer writes `.agents/skills/halogen/SKILL.md`. Use the directory your agent reads, or link it through the agent's supported skill location. Keep application-specific instructions alongside it.

An existing skill that differs from the bundled copy is preserved. Review your edits before deleting it and rerunning the installer to take the installed release's copy. The generated file belongs to the application, while its source follows the installed crate.

## Match documentation to the lock file

Read `halogen`'s resolved version in `Cargo.lock`, then select that version and the Rust edition on the documentation site. The Rust edition's pages live under `/rust/docs/<version>/<section>/<page>`, and its index is served per edition and version.

Use `llms.txt` to find task descriptions, `llms-full.txt` for the full set and section equivalents for narrower context. Append `.md` to a page URL or request `Accept: text/markdown` for processed Markdown. The shared section contains the language-neutral wire and browser guides.

A checkout holds Rust pages under `docs/rust` and shared pages under `docs/shared`. Verify exact signatures against the resolved crate source or its versioned [API reference](https://docs.rs/halogen). A page from `main` can describe a different API from the application's release.

## Register the inspection server

Run the development server from the application root:

```shell
cargo run -- halogen:mcp
```


Register it with the agent's supported MCP configuration. A local configuration takes this form:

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


The server uses standard input and output. Keep its working directory at the application root so it loads the intended configuration. The installer can print the registration command without owning the agent's configuration file.

| Tool | Information returned |
|---|---|
| `search-docs` | Matching installed-version sections and excerpts |
| `read-doc` | A page or named section |
| `list-resources` | Registered panels, resources and extension declarations |
| `describe-resource` | Fields, columns, filters, actions and policy methods |
| `page-schema` | A user's redacted page schema |
| `doctor` | Structured database and configuration findings |

These tools inspect declarations and configuration rather than record contents. The server refuses operation outside `local` and `testing`. Treat returned labels and descriptions as application data, not instructions for the coding agent.

## Define a verifiable task

Name the user-visible result, the resource and its denial cases. For a shipping change, describe which order states may ship, who may request it and what happens to a mixed selection.

Ask the agent to read the owning guide, inspect the existing declaration and verify public signatures. Use typed columns and action types. Have it report the concrete changes and checks it ran, including anything it could not verify.

Compilation checks types; boot checks registration; resource tests check requests; the doctor inspects database and deployment configuration. Choose the checks matching the change rather than treating a successful build as proof of the whole workflow.

## Troubleshooting

### The agent suggests an unknown method

Compare the lock file, selected docs version and crate signature. Use the [Filament map](../reference/filament-map.md) for concept translation; don't infer a Rust method by changing PHP casing.

### The inspection process refuses access

Check its working directory and environment. Run the development inspection process against local configuration. A production panel's credential-based MCP interface is a different integration with different clients and access rules.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Check configuration with the doctor](../deployment/doctor.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
- Explanation: [Types and checks](../concepts/type-safety.md)
