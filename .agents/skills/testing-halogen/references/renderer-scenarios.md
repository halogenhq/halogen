# Renderer scenarios

`@halogenhq/conformance` holds the behaviour that every renderer must have. A scenario is written once and runs in the React, Vue and Svelte renderers.

## Where a test goes

| The test is about | Where |
|---|---|
| What a user sees, does or hears in the panel | A suite in `packages/conformance/src/` |
| How a built-in draws in one state | A case in `conformance/corpus/v1/` |
| A hook, a store, a chunk, a count of renders or a class name | The renderer's own test, beside the component |
| Drag, scroll, layout, contrast, a real caret or a real server | `conformance/browser/` |

Look for the scenario in the suites first. Add to it before you write another.

## The suites

| Suite | Area |
|---|---|
| `runCorpus`, `runElements` | Every built-in in its states, and custom elements |
| `runFields`, `runSelects`, `runDates`, `runUploads`, `runItems` | One field, by kind |
| `runEditors` | An editor of Markdown, code or rich text |
| `runForms`, `runLayouts` | A form around its fields, and its tabs, wizard and table of contents |
| `runList` | What a list asks the server for, what the browser remembers of it, and its empty state |
| `runTable`, `runFilters`, `runColumns` | The table on screen, its filters and its cells |
| `runEntries` | A View page |
| `runManagers`, `runActivity` | The records related to a record, and its activity |
| `runActions` | Actions and their modals |
| `runNetwork` | A dialog whose code the network dropped |
| `runWidgets` | A dashboard's widgets |
| `runShell` | The panel around the page, its side panel, its notifications and a lost connection |
| `runPalette` | The command palette |
| `runPages` | What a record's page and a dashboard have around their content, the home without a dashboard, an error page and a page that fails |
| `runAccounts` | The pages on which a user logs in, confirms, consents and keeps their account, and a page with the host's form |
| `runAssistant` | The assistant beside a page: messages, answers, proposals, conversations and screens |
| `runDiscussions` | A record's discussion, its mentions and the assistant's answers in it. Its binding makes typed text count as the user's |

Each renderer binds a suite in `src/conformance/<area>.test.ts`, which holds one call. `src/test/mount-scene` gives the `mount` that they all share: it draws a scene with the renderer's components on a page without a server. A suite that you add gets a binding in all three, an export in `src/index.ts` and a row in the package's README and in `docs/shared/index.md`.

## Write a scenario

- Say what the user gets in the title: `it('gives the focus back to its trigger as the user cancels')`.
- Query by role, label and text. Act with a click, a typed text or a key.
- Name no UI framework, component or class. `npm run neutrality:check` fails on a framework in the package.
- Take the expected values from the contract and Halogen's rules.
- Group scenarios with `describe`, so that the failure reads as a sentence.

The helpers are in `harness.ts`:

| Helper | Use |
|---|---|
| `stage(mount)` | `show` draws a scene, `clear` removes it, `audit` runs axe. A test fails on an error in the console |
| `recordVisits()` | The visits that the panel asks Inertia's router for, with their query, data and options |
| `server()` | The requests of Inertia's HTTP client, with the answers that a test gives |
| `get`, `find`, `labelled` | An element, once it shows. They wait for lazy chunks |
| `click`, `type`, `press`, `focus`, `tabTo`, `blur`, `choose` | One act of the user, and the drawing after it |
| `said`, `described`, `announced` | What an element says, what describes it and what the live regions read out |
| `inVietnamese`, `sayVietnamese` | A panel in another language, and its words |

`formPage(mount)` of `form-page.ts` draws a create or edit page. `saved()` gives the values as the form's own save sends them, so read a field through it. `posts.ts` has the list that the tables and the actions use. `panelPage(mount)` of `panel-page.ts` draws a resource's page in the whole panel. A scene with a `component`, such as `Halogen/Auth/Login`, draws any other page, with its props in `props.page`.

Some things to know:

- The page's address is `props.page.url`, not `history`. A scene with a `component` has it in `address`, since its page may have a `url` prop.
- Buttons in a list share one tooltip. For what describes one, use the `description` option of a role query.
- jsdom has no layout. Mock `window.innerWidth` for a phone, and leave the rest to the browser suite.
- Call `audit` once for each state that looks different, while its dialog or list is open.

## Prove it

A scenario that can't fail tests nothing. Break the behaviour in each renderer, see the scenario fail in all three, then undo.

```sh
npx vitest run src/conformance/table
```

Run it in `packages/react`, `packages/vue` and `packages/svelte`. When one renderer alone fails, fix the renderer. When all three fail, look at the scenario first, then at core. Never skip a scenario for one renderer.

Then delete the renderers' own tests that the scenario replaces.
