# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it | Size | Phase |
|---|---|---|---|
| Go keeps no label of what a message shares | A client that reads a conversation finds `metadata.shared` on the user's message in Rust and PHP, and nothing in Go. The case `assistant/a-closed-resources-page-shares-nothing` waits for it in the Go Forge's `known-missing.json` | S | P56 |
| The sidebar's top fade stays once its list no longer scrolls | Someone who scrolls the open sidebar in Chrome and then closes groups until the list fits reads its first item greyed until the page reloads. Chromium keeps a finished scroll animation when its scroller has nothing left to scroll | S | |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| Attach and Detach in the owner's history | A manager who attaches a tag in a post's relation manager finds nothing about it in the post's history, in every language. The Forge would use it for a post's tags | M | |
| Sort by a related total with the framework's own filtered aggregate, in Rust | A list on SQLite sorts slowly by a sum, an average, a maximum or a minimum of a related resource with soft deletes, once it has thousands of records. Laravel Rust orders by a filtered count alone, and [rust#1536](https://github.com/laravel/rust-framework/issues/1536), which asked for the others, closed as not planned. If they come, Halogen's own subquery in `RelationFact::total` goes. The Forge would use it for what each writer was paid | S | |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
