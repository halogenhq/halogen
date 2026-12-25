# @halogenhq/conformance

[![npm](https://img.shields.io/npm/v/@halogenhq/conformance)](https://www.npmjs.com/package/@halogenhq/conformance)

Tests for the renderers and plugins of [Halogen](https://halogenhq.dev), open-source admin panels for Laravel.

Install it to check that your renderer or your plugin's elements behave as the panel expects, accessibility included.

## Install

```shell
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
```

Use the same version as `@halogenhq/core`.

## Test a renderer

Write a `mount` function for your renderer, and run the suites in a Vitest file:

```ts
// @vitest-environment jsdom
import { runActions, runElements, runList } from '@halogenhq/conformance';
import { mount } from './conformance-mount';

runElements({ mount });
runList({ mount });
runActions({ mount });
```

| Suite         | What it checks                                                        |
| ------------- | --------------------------------------------------------------------- |
| `runCorpus`   | Every built-in field, column, entry and widget draws                  |
| `runElements` | Custom elements get their values and send their changes               |
| `runList`     | What a list asks the server for, and which records a selection covers |
| `runActions`  | How an action runs from a button, a dialog and a link                 |

## Test a plugin

`runPluginElements`, from `@halogenhq/conformance/plugin`, checks a plugin's elements without a renderer.

The [guide](https://halogenhq.dev/docs/0.x/shared#frontend-conformance) shows how to write `mount`, and the [element contract](https://halogenhq.dev/docs/0.x/shared/element-contract) says what an element must do.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
