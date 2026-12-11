---
title: "Test frontend contracts and accessibility"
description: Exercise the schema corpus, custom-element host contract, accessibility checks and complete browser workflows.
type: how-to
related:
  - shared/renderer-contract
  - shared/element-contract
  - shared/accessibility
prerequisites:
  - shared/schema
---

Frontend conformance checks that a renderer draws the contract and hosts extensions. Application checks then verify the behavior inside your own components.

Work from a Halogen checkout. `@halogenhq/conformance` is a private workspace package, and its suites use Vitest, Testing Library and axe. Install the root npm workspace before running a renderer's tests.

## Mount the real renderer

Implement the scene adapter using the `Mount` type exported by the conformance package. It takes `(scene, container)` and returns an unmount function or a promise of one. Cleanup can also be asynchronous.

Scenes cover forms, infolists, lists, widgets, render hooks, custom pages, actions, resource pages and notifications. They supply the schema and fixture data; the adapter binds them to the renderer's actual components and contexts.

Don't reimplement control behavior inside the adapter. The suite must click and inspect the same DOM a user receives.

## Register the suites

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
```

The dependency key above is React's. Another renderer passes its own icon package's declared version, which must match the contract's Lucide release.

| Suite | Verifies |
|---|---|
| `runCorpus` | All bundled schema versions, built-ins and states, expected roles and labels, container layout, interactions, console errors and axe violations |
| `runElements` | Every element kind, preconnection properties, labels, field changes and blur, widget and hook data, page layout events and header actions |

Run the React workspace suite from the repository root:

```shell
npm test --workspace @halogenhq/react
```

A corpus failure on an unknown component indicates missing drawing coverage. An icon-version failure identifies a dependency mismatch. A console error or axe failure remains a failure even when the visible text looks correct.

## Test application content

For a field, test label activation, input, clearing, blur, validation, disabled state and focus retention. For an element, also test removal, cleanup and reconnection. For a page, check layout title, breadcrumbs, authorized actions and failed loading.

Use role and label queries before implementation-specific selectors. Typed props generated from an extension's JSON Schema catch shape mismatches; they don't prove interaction or accessibility.

## Exercise a running panel

`conformance/browser` holds shared Playwright scenarios against The Forge. Its backend selection uses `HALOGEN_BACKEND`; renderer projects keep their own screenshots and can tag renderer-specific cases. Follow the [edition browser guide](../rust/testing/browser-tests.md) to start its server and select the project.

The scenarios check complete requests and transitions in light and dark at six widths from 390 to 1920 pixels. Use a free development port from 8001 upward in this repository. Record server failures as server failures rather than replacing their results in the browser adapter.

## Review accessibility manually

Axe detects a subset of WCAG issues. Check keyboard-only completion, visible focus under sticky regions, screen-reader announcements, enlarged text and motion preferences. Inspect theme overrides for contrast across hover, selected and invalid states.

For regression screenshots, stabilize only incidental data such as marked chart labels. Keep state changes and error feedback visible so the baseline can detect a broken interaction.

## See also

- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [Renderer requirements](renderer-contract.md)
- Explanation: [Accessibility responsibilities](accessibility.md)
- Reference: [Element lifecycle](element-contract.md)
