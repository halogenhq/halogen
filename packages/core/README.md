# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/javascript-packages)

Framework-free frontend code for Halogen, open-source admin panels for Laravel.

Core gives a renderer, plugin or custom component the panel's schema types, form and table logic, registry and design tokens.

## Install

Use the version that matches your backend and renderer.

```shell
npm install --save-dev @halogenhq/core
```

## Use the panel's language

Core exports its interface messages as `@halogenhq/core/lang/en.json` and `@halogenhq/core/lang/vi.json`. Both backends embed both catalogs. English is the fallback. Official plugins also supply English and Vietnamese.

In a panel, call `translator(props)` after the renderer loads `panel.catalogUrl`. The result includes the host's [message overrides and additional languages](https://halogenhq.dev/docs/0.x/shared/catalog-and-icons). Use the JSON exports directly in tests that need the built-in wording.

## Format a price

Use `panel.formattingLocale` for numbers. It can differ from `panel.locale`, which selects interface messages. This example displays a price stored in cents for a reader in the United States.

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { locale: 'en-US', currency: 'USD', divideBy: 100 });
// "$1,250.50"
```

Find the other exports in the [core reference](https://halogenhq.dev/docs/0.x/shared/javascript-packages) or follow the component registration example for [Rust](https://halogenhq.dev/rust/docs/0.x/customization/custom-components#draw) and [Go](https://halogenhq.dev/go/docs/0.x/customization/custom-components#draw).

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
