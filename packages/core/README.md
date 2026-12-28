# @halogenhq/core

[![npm](https://img.shields.io/npm/v/@halogenhq/core)](https://www.npmjs.com/package/@halogenhq/core)

What every renderer of [Halogen](https://halogenhq.dev) shares. Halogen is open-source admin panels for Laravel.

You don't need this package to run a panel. Install it to write a custom component, a plugin or a renderer. It has the panel's TypeScript types, its form and table logic, its messages and its design tokens, and it uses no UI framework.

## Install

```shell
npm install --save-dev @halogenhq/core
```

Use the same version as your Halogen package.

## Format a price

```ts
import { formatNumber } from '@halogenhq/core';

const price = formatNumber(125050, { locale: 'en-US', currency: 'USD', divideBy: 100 });
// "$1,250.50"
```

In a component, pass `panel.formattingLocale` as the `locale`, so that numbers follow the reader's choice.

## Translate a message

`translator(props)` returns the panel's messages in the reader's language, with your application's own on top. English and Vietnamese ship with the package, as `@halogenhq/core/lang/en.json` and `@halogenhq/core/lang/vi.json`.

The [reference](https://halogenhq.dev/docs/0.x/shared/javascript-packages) says what each part does, and which exports you may rely on.

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
