# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it and how |
|---|---|
| The options route takes the first of two fields that sit on one column | A form with one `Select` for the create page and another for the edit page on the same column: a search in the second offers the options of the first. The request needs to name its operation, which changes the contract and the three renderers |
| In PHP, an upload takes the first of two fields that sit on one column | The same form with two `FileUpload` fields: an upload on the edit page answers `403`. Rust and Go take the field of the page |
| In PHP, a `PATCH` of the edit page that leaves out a required field saves | A script or a test that sends part of a form. Rust and Go refuse it, as the contract's `required` says. The API, MCP, a cell and a section stay partial |
| Over MCP, PHP runs an action of no record that comes with an empty `selection` | An AI app that fills every argument. Rust and Go refuse the call |
| Over the API, Rust and Go answer `404` to an action of no record that comes with `keys` | A script with a wrong body, which reads that the action is missing. PHP answers `422` at `/selection` |
| Rust and Go refuse `soft_deletes` on a nested resource | A host whose child model has a trash. PHP allows it |
| In Rust and Go, a relation manager has no options route for a filter on a relationship | An `OrdersRelationManager` with a `SelectFilter` that searches the customers. PHP offers them, and Rust and Go only answer for the fields of a filter's form |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| The assistant in a record's discussion | D55 keeps it for 1.0 | L | P56 |
| Screens inside Claude, ChatGPT and VS Code, through MCP Apps | D50 | L | P55 |
| The label of a related record in the activity log | A manager who opens the history of a post reads "Reviewer: Empty → 2" and can't tell who 2 is, in every language. Choose first: keep the label at the write, as `record_title` is kept, or read it when the page shows the entry, which gives the current name, and none once the record is gone. The Forge would use it for a post's reviewer | M | |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
