# @halogenhq/conformance

The suites that say when a Halogen renderer is complete, and when a plugin's custom elements keep the element contract. They name no UI framework: a renderer passes them a function that mounts a scene with its own components, and a plugin passes them its own module. They run under Vitest, click with Testing Library, query by role, label and text, and fail on a console error or an axe violation of WCAG 2.2 A or AA.

The package's version is `@halogenhq/core`'s: install the two at the same version, the one of the Halogen release that you build against.

## Exports

| Specifier                         | Contents                                                                                                                    |
| --------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `@halogenhq/conformance`          | `runCorpus` and `runElements`, a renderer's suites, with the schema corpus of every version bundled in, and the `Mount` type |
| `@halogenhq/conformance/elements` | The element fixtures: a custom element of each kind that the panel hosts, defined as the module is imported                 |
| `@halogenhq/conformance/plugin`   | `runPluginElements`, which checks a plugin's own custom elements with no renderer, and leaves the corpus out                |

## A renderer's suites

A renderer's binding implements `Mount`: it takes a scene and a container, renders the scene with the renderer's components, and returns its unmount function.

```ts
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-static'] });
runElements({ mount });
```

`runCorpus` registers a test for each case of the schema corpus, `conformance/corpus` in Halogen's repository, of every version the package holds, so a renderer keeps drawing the version before its own. Each case renders, clicks what it clicks and fails when the page doesn't show what it expects, when a component renders as unknown, when a frozen CSS hook that the case's kind carries is missing, or when the page sets a `data-halogen-*` attribute, a value or a state that the hooks don't have. `lucide` is the release of the renderer's icon package, which must be the one whose icons the schema lists.

`runElements` registers the fixtures of `@halogenhq/conformance/elements` as the server's custom components and renders each kind where the panel hosts it: a field's control under its label, a table's cell, an entry, a widget, a render hook's component and a custom page with its header actions.

## A plugin's custom elements

A plugin checks the elements its module registers with `registerHalogenElement`, hosted the way every renderer hosts them:

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

```ts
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
            props: { value: '/posts/rust-in-production' },
            input: { value: '/posts/rust-in-practice', detail: '/posts/rust-in-practice' },
        },
    ],
});
```

A case names the element's kind (`field`, `column`, `entry`, `widget`, `hook` or `page`), the component name it registers under, the props the panel sets on it as properties before it connects, and what it must then show. A field's case fails when its label names no control inside the element, when the control doesn't carry `describedBy`, or when typing into it dispatches no bubbling `halogen-change` with the expected detail; a page's fails when it dispatches another `halogen-layout` detail. Every case fails when the module doesn't define the registered tag, when the element renders into a shadow root, when anything logs an error and when axe finds a violation.

## Development

The package is a workspace of Halogen's npm workspaces: run `npm ci` at the repository's root, then `npm run check`, `types:check`, `test` and `build` there, or in `packages/conformance` for this package alone. Its own tests (`src/contract.test.ts`) compile the contract with Ajv and validate the corpus and the presence cases against it. `npm run build` writes the library build into `dist/`, with the corpus bundled in.
