# @halogenhq/conformance

[![npm](https://img.shields.io/npm/v/@halogenhq/conformance)](https://www.npmjs.com/package/@halogenhq/conformance)

Tests for the renderers and plugins of [Halogen](https://halogenhq.dev), open-source admin panels for Laravel.

They draw real pages with your components, then click, type and press keys as a user does. A test fails when the page does the wrong thing, logs an error or breaks an accessibility rule.

## Install

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

Use the same version as `@halogenhq/core`.

## Test a renderer

Write one `mount` function for your renderer. It gets a scene and an HTML element, draws the scene in the element and returns a function that removes it. `scenePage`, from `@halogenhq/conformance/scene`, gives the component, the URL and the props of the page that a scene stands on.

Then run each suite in a Vitest file of its own:

```ts
// @vitest-environment jsdom
import { runTable } from '@halogenhq/conformance';
import { mount } from './mount';

runTable({ mount });
```

| Suite            | What it checks                                                                       |
| ---------------- | ------------------------------------------------------------------------------------ |
| `runCorpus`      | Every built-in field, column, entry and widget draws in each of its states           |
| `runElements`    | Custom elements get their values and send their changes                              |
| `runFields`      | Text, numbers, phones, codes, colors, choices, tags, keys and icons                  |
| `runSelects`     | Selects: their options, the records of a relationship and a table to choose from     |
| `runDates`       | Dates, times and ranges, in their time zones                                         |
| `runUploads`     | Files: what a field takes, its order and the image editor                            |
| `runEditors`     | Markdown, code and rich text: the toolbar, images, mentions and custom blocks        |
| `runItems`       | The items of a repeater and the blocks of a builder                                  |
| `runForms`       | Conditions, live fields, errors and the actions beside a field                       |
| `runLayouts`     | Tabs, wizards and the table of contents                                              |
| `runList`        | What a list asks the server for, its empty state and what a selection covers         |
| `runTable`       | Rows, header, search, groups, pages, selection, summaries, the board and phones      |
| `runFilters`     | How each kind of filter is filled and cleared                                        |
| `runColumns`     | What each column shows, and how a cell is edited                                     |
| `runEntries`     | What each entry shows on a View page                                                 |
| `runManagers`    | The tabs of a record's relation managers, and the form of a related record           |
| `runActivity`    | What a record's change shows, how its values are restored, and the log's export      |
| `runActions`     | How an action runs from a button, a dialog, a link and a selection                   |
| `runNetwork`     | A dialog whose code the network dropped opens again from its button                  |
| `runWidgets`     | Figures and charts, and the widgets over a list                                      |
| `runShell`       | The sidebar, the top bar, the menus, the notifications and a lost connection         |
| `runPalette`     | What the command palette offers, finds and runs                                      |
| `runPages`       | A record's title, tabs and neighbours, a dashboard's filters and a failed page       |
| `runAccounts`    | Logging in, passwords, second factors, consent and the user's profile                |
| `runAssistant`   | The assistant: its answers, what it shares, its proposals, conversations and screens |
| `runDiscussions` | A record's discussion: messages, replies, mentions and the assistant's answers       |

`runCorpus` also takes `lucide`, the exact version of the icon package that your renderer uses.

## Test a plugin

`runPluginElements`, from `@halogenhq/conformance/plugin`, checks a plugin's elements without a renderer.

The [guide](https://halogenhq.dev/docs/0.x/shared#frontend-conformance) shows both in full, and the [element contract](https://halogenhq.dev/docs/0.x/shared/element-contract) says what an element must do.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
