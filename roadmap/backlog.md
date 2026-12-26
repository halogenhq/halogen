# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it and how |
|---|---|
| The options route takes the first of two fields that sit on one column | A form with one `Select` for the create page and another for the edit page on the same column: a search in the second offers the options of the first. The request needs to name its operation, which changes the contract and the three renderers |
| Rust and Go refuse `soft_deletes` on a nested resource | A host whose child model has a trash. PHP allows it |
| In Rust and Go, a relation manager has no options route for a filter on a relationship | An `OrdersRelationManager` with a `SelectFilter` that searches the customers. PHP offers them, and Rust and Go only answer for the fields of a filter's form |
| A filter with a form shows its label alone above a relation manager's table | The same table with a price filter: its chip says "Price" where the list says "From $50". No language sends `filterIndicators` there, which the contract's `RelationManagerTable` lacks |
| In PHP, a save that is both out of date and invalid shows the errors before the conflict | Two people edit one record, and the second leaves a required field empty. They fix it, save again and only then read about the other change. Rust and Go show the conflict first |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| The assistant in a record's discussion | D55 keeps it for 1.0 | L | P56 |
| Screens inside Claude, ChatGPT and VS Code, through MCP Apps | D50 | L | P55 |
| The label of a related record in the activity log | A manager who opens the history of a post reads "Reviewer: Empty → 2" and can't tell who 2 is, in every language. Choose first: keep the label at the write, as `record_title` is kept, or read it when the page shows the entry, which gives the current name, and none once the record is gone. The Forge would use it for a post's reviewer | M | |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
