# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it | Size | Phase |
|---|---|---|---|
| Go keeps no label of what a message shares | A client that reads a conversation finds `metadata.shared` on the user's message in Rust and PHP, and nothing in Go. The case `assistant/a-closed-resources-page-shares-nothing` waits for it in the Go Forge's `known-missing.json` | S | P56 |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| The assistant in a record's discussion | D55 keeps it for 1.0 | L | P56 |
| Screens inside Claude, ChatGPT and VS Code, through MCP Apps | D50 | L | P55 |
| The label of a related record in the activity log | A manager who opens the history of a post reads "Reviewer: Empty → 2" and can't tell who 2 is, in every language. Choose first: keep the label at the write, as `record_title` is kept, or read it when the page shows the entry, which gives the current name, and none once the record is gone. The Forge would use it for a post's reviewer | M | |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
