---
title: "Test frontend contracts and accessibility"
description: Run the schema corpus and the element cases against a renderer, the plugin cases against a plugin's custom elements, and the browser suite against a running panel.
type: how-to
related:
  - shared/renderer-contract
  - shared/element-contract
  - shared/css-hooks
  - shared/accessibility
prerequisites:
  - shared/schema
---

Frontend conformance checks that a renderer draws the contract and hosts extensions, and that a plugin's custom elements keep the element contract. Your own tests then check the behavior inside your components.

`@halogenhq/conformance` holds the suites. It is published on npm with `@halogenhq/core` and `@halogenhq/react`, at the same version, and its suites run under Vitest with Testing Library and axe, which it takes as peer dependencies.

## Mount the real renderer

A renderer's binding implements the `Mount` type that the package exports. It takes `(scene, container)` and returns an unmount function, or a promise of one, so cleanup may be asynchronous.

Scenes cover forms, infolists, lists, widgets, whole dashboards, render hooks, custom pages, actions, resource pages and notifications. Each supplies the schema and its data; the binding renders them with the renderer's own components and contexts. A dashboard's scene is the dashboard's page at its URL with no filter applied: its title, its filters above the widgets or behind the header's button, and its widgets in its columns, with each widget's data under its name.

Don't reimplement a control's behavior in the binding. The suites click and read the same DOM a user receives.

## Register the renderer's suites

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
```

The dependency key above is React's. Another renderer passes the declared version of its own icon package, which must be the contract's Lucide release.

| Suite | Checks |
|---|---|
| `runCorpus` | Every bundled schema version: built-ins and their states, the dashboards' pages, the roles and labels each case expects, container layout, interactions, the [CSS hooks](css-hooks.md) each case's kind carries, console errors and axe violations |
| `runElements` | Every kind of element, properties set before connection, labels, field changes and blur, widget and hook data, a page's layout events and its header actions |

In this repository, run the React renderer's suites from the root:

```shell
npm test --workspace @halogenhq/react
```

A corpus case that fails on an unknown component means the renderer doesn't draw it yet. A failed icon version names a dependency mismatch. A missing or unknown `data-halogen-*` hook fails the case, as a console error or an axe violation does, even when the visible text looks right.

## Test a plugin's custom elements

A plugin that ships custom elements checks them against the [element contract](element-contract.md) with `@halogenhq/conformance/plugin`, an entry that needs no renderer and leaves the corpus out. Install the package at the version of the `@halogenhq/core` that the plugin builds against, with the suite's peers and a DOM for Vitest:

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

`runPluginElements` imports the plugin's module, which registers each element as the panel's page loads it, and runs a test for each case:

```ts {title="tests/elements.test.ts"}
// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

runPluginElements({
    load: () => import('../dist/redirects.js'),
    cases: [
        {
            name: 'the target field',
            kind: 'field',
            component: 'RedirectTarget',
            label: 'Target URL',
            helperText: 'Where the old link sends its readers.',
            props: { value: '/posts/rust-in-production' },
            input: { value: '/posts/rust-in-practice', detail: '/posts/rust-in-practice' },
        },
        {
            name: 'the notice under a renamed post',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { text: 'Renamed posts keep their old links.' } },
            expect: [{ text: 'Renamed posts keep their old links.' }],
        },
    ],
});
```

A case names the element's `kind` (`field`, `column`, `entry`, `widget`, `hook` or `page`), the `component` name it registers under, the `props` the panel sets on it and what it must then show, as `expect` queries by role, label or text. The suite hosts the element as every renderer does: it sets the props as properties before the element connects, and puts a field's control under its label, with `controlId` and `describedBy` beside the helper text and the error.

| Case | Fails when |
|---|---|
| Every kind | The module doesn't define the registered tag, the element renders into a shadow root, it doesn't show what `expect` asks, anything logs an error, or axe finds a WCAG 2.2 A or AA violation |
| `field` | The label names no control inside the element, the control doesn't carry `describedBy` as its `aria-describedby`, or typing `input.value` dispatches no bubbling `halogen-change` with `input.detail` |
| `page` | The element doesn't dispatch `halogen-layout` with the case's `layout` |

The suite checks the contract, not your control's behavior: add tests of your own for clearing, validation, disabled states and reconnection.

## Test application content

For a field, test label activation, input, clearing, blur, validation, the disabled state and focus retention. For an element, test removal, cleanup and reconnection too. For a page, check its layout's title, its breadcrumbs, its authorized actions and a failed load.

Query by role and label before any selector of a renderer's markup. Props typed from an extension's JSON Schema catch a wrong shape; they don't prove interaction or accessibility.

## Exercise a running panel

`conformance/browser` holds the Playwright scenarios shared by every renderer, against The Forge. `HALOGEN_BACKEND` chooses its backend; each renderer's project keeps its own screenshots and can tag the scenarios that only it runs. Follow the [edition's browser guide](../rust/testing/browser-tests.md) to start the server and choose the project.

The scenarios check complete requests and transitions, walk every page at six widths from 390 to 1920 pixels, and compare screenshots in light and dark at 390 and 1440 pixels. Their selector lint lets a scenario select the panel's markup by roles, labels and the frozen [CSS hooks](css-hooks.md) alone. Use a free port from 8001 upward in this repository. Record a server failure as a server failure rather than working around it in the browser adapter.

## Review accessibility by hand

Axe finds a subset of WCAG issues. Check keyboard-only completion, visible focus under sticky regions, screen-reader announcements, enlarged text and motion preferences. Check a theme's overrides for contrast in hover, selected and invalid states.

For regression screenshots, hide only incidental data, such as marked chart labels. Keep state changes and error feedback visible, so the baseline catches a broken interaction.

## See also

- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Element lifecycle](element-contract.md)
- Reference: [CSS hooks](css-hooks.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
