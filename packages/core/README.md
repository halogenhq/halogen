# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/javascript-core)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package supplies the schema types, the form and table logic, the component registry, the design tokens and the translations. It has no UI framework dependency. Use it to build a renderer, a plugin or a custom component.

## Install

```shell
npm install --save-dev @halogenhq/core
```

Keep it on the same Halogen release as your backend and renderer.

## Example

Format a price in the panel's formatting locale:

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { currency: 'USD', divideBy: 100 }, 'en-US');
```

The [core reference](https://halogenhq.dev/docs/0.x/shared/javascript-core) lists the exports, and the [custom component guide](https://halogenhq.dev/docs/0.x/shared/custom-components) shows how a component joins the panel.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
