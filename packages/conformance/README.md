# @halogenhq/conformance

[![npm](https://img.shields.io/npm/v/@halogenhq/conformance)](https://www.npmjs.com/package/@halogenhq/conformance) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/write-a-renderer#frontend-conformance)

Conformance suites for the renderers and plugins of Halogen, open-source admin panels for Laravel.

This package tests renderers and custom elements against Halogen's shared contract. It supplies the schema corpus, the element fixtures, the list's and the action's cases and the suites for behaviour and accessibility. The suites have no UI framework dependency.

## Install

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

Keep it on the same release as `@halogenhq/core`.

## Example

Implement a `Mount` binding for your renderer, then register its suites in a Vitest file:

```ts
// @vitest-environment jsdom
import { runActions, runElements, runList } from '@halogenhq/conformance';
import { mount } from './conformance-mount';

runElements({ mount });
runList({ mount });
runActions({ mount });
```

Use `runCorpus` for the built-in schemas, `runList` for what a list asks the server for and what its selection runs on, `runActions` for how an action runs from its trigger, its modal and a link, and `runPluginElements` from `@halogenhq/conformance/plugin` for a plugin's elements. The [frontend conformance guide](https://halogenhq.dev/docs/0.x/shared/write-a-renderer#frontend-conformance) explains the binding and the suites, and the [element contract](https://halogenhq.dev/docs/0.x/shared/element-contract) defines what they expect.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
