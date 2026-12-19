# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/javascript-core)

Halogen builds admin panels on Laravel for Rust and Laravel for Go. Use this package to write a custom component, plugin or renderer. It provides schema types, form and table logic, the component registry and design tokens without a UI framework dependency.

Halogen maintains complete English (`en`) and Vietnamese (`vi`) messages in core and every official plugin. Hosts add other locales through their own [message catalogs](https://halogenhq.dev/docs/0.x/shared/catalog). English is the fallback.

## Install

Match the version of your backend and renderer.

```shell
npm install --save-dev @halogenhq/core
```

## Example

Format a price stored in cents for a reader in the United States.

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { locale: 'en-US', currency: 'USD', divideBy: 100 });
// "$1,250.50"
```

In a panel, pass `panel.formattingLocale` as `locale` to match the table's prices. The panel selects interface messages separately with `panel.locale`.

See the [core reference](https://halogenhq.dev/docs/0.x/shared/javascript-core) for exports and the [custom component guide](https://halogenhq.dev/docs/0.x/shared/custom-components) for registration.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
