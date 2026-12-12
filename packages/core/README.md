# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/main/shared/javascript-core)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package supplies schema types, form and table logic, the component registry, design tokens and translations. It has no UI framework dependency. Use it when building a renderer, plugin or custom component.

## Install

```shell
npm install --save-dev @halogenhq/core
```

Keep it on the same Halogen release as your backend and renderer.

## Example

Format a price with the panel's formatting locale:

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { currency: 'USD', divideBy: 100 }, 'en-US');
```

Read the [core reference](https://halogenhq.dev/docs/main/shared/javascript-core) for exports and the [custom component guide](https://halogenhq.dev/docs/main/shared/custom-components) for integration.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
