---
title: "Test frontend contracts and accessibility"
description: Run the corpus, element, list and action suites against a renderer, the plugin cases against a plugin's elements, and the browser suite against a panel.
type: how-to
related:
  - shared/renderer-contract
  - shared/element-contract
  - shared/css-hooks
  - shared/accessibility
prerequisites:
  - shared/schema
---

Frontend conformance checks four things: that a renderer draws the contract, that it hosts extensions as the [element contract](element-contract.md) says, that its lists and actions ask the server for what the [query grammar](query.md) and the [routes](routes.md) read, and that a plugin's custom elements keep the element contract without any renderer. Your own tests cover the behavior inside your components.

`@halogenhq/conformance` holds the suites. npm publishes it with `@halogenhq/core` and `@halogenhq/react`, at the same version. Its suites run under Vitest with Testing Library and axe, which it takes as peer dependencies with `@inertiajs/core`, on Node 26 or later.

## Mount the real renderer

A renderer's binding implements the package's `Mount` type: it takes `(scene, container)`, draws the scene into the container, and resolves to an unmount function, which may itself be asynchronous.

A scene holds a schema and its data, and the binding draws it with the renderer's own components and contexts. The package's types come from `conformance/corpus/case.schema.json`, whose definitions point at the contract's schema, records and page props:

| Type | Scenes |
|---|---|
| `CorpusScene` | The corpus's five kinds: a form, an infolist, a list, a dashboard's widgets and a dashboard's whole page |
| `PreviewScene` | What the element suite and the docs' previews add: render hooks, a custom page, an action's modal, the user and tenant menus, a resource's whole page and a notification's toasts |
| `Scene` | Either |

A frozen corpus case holds no `kind` field, so `sceneKind(scene)` tells the binding what a scene shows from the keys it holds, such as `form`, `resource` or `widgets`. `isScene(scene, 'list')` narrows a scene to that kind's type, so each branch of the binding reads its own scene's fields. A list's scene carries its query in `props.query` and its page of records in `props.paginator`, which the binding gives the list as its page's props would. An action's scene opens the modal of its `open` action as it shows, as a click on its trigger does.

Don't reimplement a control's behavior in the binding. The suites click and read the same DOM that a user receives.

## Register the renderer's suites

```ts {title="src/conformance.test.ts"}
import { runActions, runCorpus, runElements, runList } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
runList({ mount });
runActions({ mount });
```

The dependency key above is React's. Another renderer passes the version of its own Lucide package, which must be core's `LUCIDE_VERSION`, the release of the contract's icons.

| Suite | Checks |
|---|---|
| `runCorpus` | That the package holds a corpus of the current schema version and the renderer pins Lucide at the contract's release. Then every case of every bundled schema version: built-ins and their states, the dashboards' pages, the roles and labels that each case expects, layouts that step at container sizes alone, clicks, the [CSS hooks](css-hooks.md) of each case's kind, console errors and axe violations |
| `runElements` | An element of each kind, with its properties set before it connects: a field's label, value, changes, blur, options and upload; a column's value, and a lazy column's placeholder; a filter's label and value; a layout's slots; an entry's and a widget's data; render hooks in lists, empty states, forms, action modals, table widgets and the user and tenant menus; and a custom page's `halogen-layout` and header actions |
| `runList` | What a list asks the server for: a sortable column's header and the other way for the column that sorts, the search once its input is still, the next page and a page size, a tab and a filter beside the list. Each visit reloads the list's props alone, keeps the page's state, and goes back to the first page. Then the selection: the bar's count of the rows, the page and every matching record but those deselected since, a bulk action's run on the selected keys in the order the user chose them, or on every matching record under the list's search, filters and tab, and a cleared selection that asks for nothing |
| `runActions` | How an action runs: at the record's endpoint as its trigger is pressed when it has no modal, at the resource's from the list's toolbar when it runs on no record, after a confirmation and never on Cancel, which gives the focus back to the trigger, and with its modal's form as the input. A modal that depends on its record reads `{resource}/{key}/action-modal` each time it opens, and shows the heading and the values that the server gives. An address such as `?action=publish&record=2` opens the action's modal on that record once the server has answered the same read |

`CSS_HOOKS` in `@halogenhq/core` freezes the hooks, with `HOOK_STATE` for a part's state and `CHART_LABELS_HOOK` for a chart's labels, so a renderer sets the names that the corpus checks.

The scenes have no server. `runList` and `runActions` read what the panel asks Inertia's router of `@inertiajs/core` for, which every framework's adapter shares, and answer the modals' reads through Inertia's HTTP client. They compare the query string that a visit sends with the [query grammar](query.md), a run's endpoint with the [routes](routes.md), and a write's body with the contract's `BulkActionRun` or the modal's input. A binding that stubs the router's methods itself does so in a hook registered before the suites, which then record the calls. Core's `createListSession`, `createSelection`, `createActionRun` and `createActionModal` run this behavior, so a renderer that binds them passes without logic of its own.

In this repository, run the React renderer's suites from the root:

```shell
npm test --workspace @halogenhq/react
```

A corpus case that fails on an unknown component names a built-in that the renderer doesn't draw. A failed Lucide check names a dependency mismatch. A missing or unknown `data-halogen-*` hook fails the case, as a console error or an axe violation does, even when the visible text looks right. A list or an action case that fails names the parameter of the query string, the endpoint, or the part of the run's body that the renderer sent otherwise.

## Test a plugin's custom elements

A plugin that ships custom elements checks them against the [element contract](element-contract.md) with `@halogenhq/conformance/plugin`, an entry that needs no renderer and leaves the corpus out. Install it at the version of the `@halogenhq/core` that the plugin builds against, with the suite's peers and a DOM for Vitest:

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

`runPluginElements` imports the plugin's module, which registers each element as the panel's page loads it, and runs a test for each case. A plugin that `make:halogen-plugin` generates with `--element` starts with its notice's case. Add one for each element that the module registers, such as a field and a filter:

```ts {title="ui/tests/elements.test.ts"}
// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

runPluginElements({
    load: () => import('../src/link-checker.js'),
    cases: [
        {
            name: 'the notice at the end of the sidebar',
            kind: 'hook',
            component: 'LinkCheckerNotice',
            props: { props: {} },
            expect: [{ text: 'Link Checker' }],
        },
        {
            name: 'the target field',
            kind: 'field',
            component: 'LinkTarget',
            label: 'Target URL',
            helperText: 'Where the old link sends its readers.',
            props: { value: '/posts/rust-in-production' },
            input: { value: '/posts/rust-in-practice', detail: '/posts/rust-in-practice' },
        },
        {
            name: 'the status filter',
            kind: 'filter',
            component: 'LinkStatus',
            label: 'Status code',
            props: {
                filter: { component: 'LinkStatus', custom: 'filter', props: null, name: 'status', label: 'Status code' },
            },
            input: { value: '404', detail: { code: '404' } },
        },
    ],
});
```

A case names the element's `kind` (`field`, `filter`, `layout`, `column`, `entry`, `widget`, `hook` or `page`), the `component` name that it registers under, the `props` that the panel sets on it, and what it must then show, as `expect` queries by role, label or text.

The suite hosts the element as every renderer does, with its props set as properties before it connects:

- A field's control sits under its label, with `controlId`, and with `describedBy` naming the helper text and the error. The field gets `options` whose `search` and `labels` resolve to no options, and an `upload` that refuses every file, unless the case's `props` give their own.
- A filter gets the id of its label as `labelId`.
- A layout's `children` render in the element's light DOM under the slots that `layoutSlot(index)` names, and `slotNames` lists those names.

| Case | Fails when |
|---|---|
| Every kind | The module doesn't define the registered tag, the element doesn't show what `expect` asks, anything logs an error, or axe finds a WCAG 2.2 A or AA violation |
| Every kind but `layout` | The element renders into a shadow root rather than its light DOM |
| `field` | The label names no control inside the element, the control's `aria-describedby` leaves out the helper text or the error, or typing `input.value` dispatches no bubbling `halogen-change` with `input.detail` |
| `filter` | The label names no control inside the element, or typing `input.value` dispatches no bubbling `halogen-change` with `input.detail`, the filter's next value |
| `layout` | The element attaches no open shadow root, or a child isn't assigned to the `<slot>` of its name in that root |
| `page` | The element doesn't dispatch `halogen-layout` with the case's `layout` |

A layout's shadow root is open because a closed root hides its slots from the children's `assignedSlot` and its markup from axe. jsdom lays nothing out, so contrast is left to the browser suite. The suite checks the contract, not your control's behavior, so add tests of your own for clearing, validation, disabled states and reconnection.

## Test application content

For a field or a filter, test label activation, input, clearing, blur, validation, the disabled state and focus retention. For an element, test removal, cleanup and reconnection too. For a page, check its layout's title, its breadcrumbs, its authorized actions and a failed load.

Query by role and label before any selector of a renderer's markup. Props typed from an extension's JSON Schema catch a wrong shape, but they don't prove interaction or accessibility.

## Exercise a running panel

`conformance/browser` holds the Playwright scenarios that every renderer shares, against The Forge in the language that `HALOGEN_BACKEND` chooses: `rust` by default, or `go`. Each renderer's projects keep their own screenshots, and a scenario about one renderer's internals carries its tag, such as `@react`, and runs in that renderer's projects alone. Follow your language's [browser guide](../rust/testing/browser-tests.md) to start the server and choose the project.

The scenarios check complete requests and transitions, and walk every page at six widths from 390 to 1920 pixels. They compare screenshots in light and dark at 390 and 1440 pixels, and in the compact density at 1440. Their lint lets a scenario select the panel's markup by roles, labels and the frozen [CSS hooks](css-hooks.md) alone. In this repository, serve on a free port from 8001 upward. Record a server's failure as the server's, rather than working around it in the browser adapter.

## Review accessibility by hand

Axe finds a subset of WCAG issues. Check keyboard-only completion, visible focus under sticky regions, screen reader announcements, enlarged text and motion preferences. Check a theme's overrides for contrast in hover, selected and invalid states.

For regression screenshots, hide only incidental data, such as marked chart labels. Keep state changes and error feedback visible, so the baseline catches a broken interaction.

## See also

- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Query strings and saved-view state](query.md)
- Reference: [Routes](routes.md)
- Reference: [CSS hooks](css-hooks.md)
- Reference: [Custom element properties, events and lifecycle](element-contract.md)
- Explanation: [Accessibility behavior and responsibilities](accessibility.md)
