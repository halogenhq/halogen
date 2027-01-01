# Halogen's conformance data

Read this if you write a backend or a renderer for Halogen, or change how one behaves.

Every backend and every renderer passes the cases here, each with its own test runner. The data names no language. If a difference between languages is accepted, it is in the data with its reason. Expected values come from the [contract](../contract/README.md) and its rules, never from one language's output.

| Folder | What it holds |
|---|---|
| `corpus` | What the builders emit for every built-in in its states. Every renderer draws it |
| `contract` | The presence cases: each field that may be absent or `null`, in each state |
| `vectors` | The [cases that every backend's logic answers the same](#vectors) |
| `parity` | What builder parity allows. `known-missing.json` lists the corpus files that a language doesn't build, with the phase that will. `accepted.json` lists the differences kept on purpose, with their reason |
| `http` | The HTTP cases by area, described by `case.schema.json`. Each Forge answers them as a persona of its `Role`. `walks/` visits every page of each resource. The Shops answer `home/`, the home of a panel without a dashboard, `releases/`, a model with a column named `version` on a panel of the test's own, `smoke/`, which walks each of their resources, and `samples/`, the docs' samples that need a database |
| `dev-mcp` | The development server: its tools with what each takes and answers (`server.json`), the calls that every Forge answers the same (`cases.json`), and the rule of the docs search with its cases (`search.json`) |
| `previews` | The scenes of the docs' live previews, frozen. Each Shop builds them and compares. [A command](../.agents/skills/testing-halogen/references/samples-and-previews.md#change-a-scene) writes the builders' part, and a person reviews its diff |
| `assistant` | The [assistant's data](#assistant) |
| `browser` | The browser suite: Playwright scenarios and accessibility, against the Forge that `HALOGEN_LANGUAGE` names. See [Running the browser scenarios](../examples/forge/README.md#running-the-browser-scenarios) |

## Vectors

| File | What its cases cover |
|---|---|
| `expr-cases.json`, `field-state-cases.json` | Expressions and field states. Core runs them too |
| `names.json` | Wire names |
| `ability-names.json` | The names of the abilities that a panel checks |
| `stored-names.json` | The names and keys that a backend stores in the framework's string columns |
| `login-keys.json` | The spellings of a login that a throttle counts as one |
| `user-agents.json` | The browser, the system and the kind of device that a user agent stands for |
| `averages.json` | A decimal column's average |
| `brand-icons.json` | The browser tab's icon of a panel that sets none, from its brand name |
| `csv-cells.json` | The cells of a CSV file that a spreadsheet would run as a formula, as an export writes them and an import reads them back |
| `activity-cells.json` | What the export of the activity log writes for the values of a change |
| `list-cells.json` | The cell that an export writes for a list, and the items that an import reads from a cell |
| `csv-encodings.json` | The encodings that `csvEncoding` takes, and the text that an import reads in a CSV file's bytes |
| `csv-files.json` | What an import reads in a CSV file, and the files it refuses |
| `imports.json` | The header that an import's column reads, and the value that a cell stands for by its form field |
| `date-ranges.json` | The days that a named range stands for, in a time zone and a locale |
| `stat-ranges.json` | The periods that a stat's range compares, in a time zone |
| `trend-buckets.json` | The buckets of a trend and the records that each counts, in a time zone |
| `dashboard-layouts.json` | The widgets that a user's layout of a dashboard shows after the application changes them, and what a write stores |
| `codes.json`, `code-cases.json` | The codes that a select of time zones, countries, currencies or languages offers, what such a select boots with, takes and refuses, and the day that each region starts its weeks on |
| `phone-numbers.json` | What a phone input writes and refuses |
| `merge-tags.json` | The merge tags of plain text, filled, and the first that a text input refuses |
| `minor-amounts.json` | The amount of a value that counts the minor unit of its currency, as a message says it. Core reads and shows them too |
| `file-types.json` | The files that a panel opens, by their first bytes |
| `file-links.json` | When a signed link to a stored file ends |
| `icon-search.json`, `icon-sets.json` | What an icon picker's search finds and in which order, and the rules of an icon set |
| `package-scripts.json` | What the generators of a component and a theme write to the application's `package.json` |
| `validation-messages.json` | The key of core's catalog that words each validation message |
| `rich-text-lengths.json` | How many characters the content of a rich editor has. Core counts them too |
| `rich-text-captions.json` | What a rich editor keeps of an image's caption, and the content's plain text |
| `rule-cases.json` | What `same` and `different` say of two fields |

## Assistant

| Path | What it holds |
|---|---|
| `streams/` | What a run streams, and the message that core builds of it |
| `providers/<wire>/` | What each provider sends and reads on its wire |
| `instructions.json` | Halogen's own instructions for the model, the same in every language |
| `script.json` | The Forge's scripted provider, described by `script.schema.json` |

## Running the suites

The `testing-halogen` skill, in [`.agents/skills`](../.agents/skills/testing-halogen/SKILL.md), has the command for each suite. [Verify the contract](../contract/README.md#verify-the-contract) has those for the corpus, the presence cases and builder parity.
