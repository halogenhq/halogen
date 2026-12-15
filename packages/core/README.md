# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/javascript-core)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package holds the schema types, the form and table logic, the component registry, the design tokens and the English messages, with no UI framework dependency. Use it to write a custom component, a plugin or a renderer.

## Install

```shell
npm install --save-dev @halogenhq/core
```

Keep it on the same Halogen release as your backend and renderer.

## Example

Write a price stored in cents:

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { locale: 'en-US', currency: 'USD', divideBy: 100 });
// "$1,250.50"
```

In a panel, pass the shared prop `panel.formattingLocale` as `locale`, so that the price reads as it does in the panel's columns.

The [core reference](https://halogenhq.dev/docs/0.x/shared/javascript-core) lists the exports, and the [custom component guide](https://halogenhq.dev/docs/0.x/shared/custom-components) shows how a component joins the panel.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
