# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it | Size | Phase |
|---|---|---|---|
| A rich editor's custom blocks don't show on the View page | Anyone who reads a record written with blocks | M | P31 |
| A finished import can stay at 100% and running until the next visit, in Rust with broadcasting | Anyone who imports | S | P17 |
| **Replicate** reads in English in every language | Every reader of a translated panel | S | P35 |
| A shared draft whose images can't be settled refuses later saves, in Rust | Editors of one text, very rarely | M | P61 |
| A table source drops its tabs, groups and reordering without a word, in Rust | A developer. Go refuses them at boot | S | P49 |
| A select filter without options shows an empty menu, in Rust | A developer. Go refuses it at boot | S | P25 |
| `TextEntry::count` and `sum` show empty in an action's modal | A developer. Refuse them at boot | S | P33 |
| A custom field in a filter's form gets text where its type says number | A developer of host components | S | P34 |
| The Rust Forge sends one issue twice under a race, and lets two images or posts take one name | People who copy its code | S | P43 |
| Some skeletons pulse under reduced motion | Users who asked for less motion | S | P35 |
| The sidebar's shortcut does nothing visible on a tablet | Tablet users with a keyboard | S | P23 |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| In Go, show or hide a built-in action for each record | Rust and Filament have it, and a policy covers only part of it | S | P70 |
| A typed URL for a relation's page | Links from a row or a notification join strings by hand | S | P50 |
| A read and write token for users who can't create records | A moderator who approves comments gets a read-only token | S | P54 |
| A select in a filter's form that searches the server | A record choice beside other fields in one filter | M | P25 |
| A phone field from `tel` | Filament's phone plugin has 2.1 million installs | S | P28 |
| The assistant in a record's discussion | D55 keeps it for 1.0 | L | P56 |
| Screens inside Claude, ChatGPT and VS Code, through MCP Apps | D50 | L | P55 |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
