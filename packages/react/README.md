# @halogenhq/react

[![npm](https://img.shields.io/npm/v/@halogenhq/react)](https://www.npmjs.com/package/@halogenhq/react) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/0.x/shared/javascript-react)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package draws Halogen's Inertia pages, forms, tables, actions and widgets with React. Each backend's renderer package embeds its prebuilt bundle. Install the npm package to build an application theme, or components that use the panel's own patterns.

## Install

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

Keep both packages on the same Halogen release as your backend.

## Example

Draw a custom column that shows the stock with the panel's status badge:

```tsx
import type { CustomColumnProps } from '@halogenhq/core';
import { StatusBadge } from '@halogenhq/react';

export default function StockLevel({ value }: CustomColumnProps<unknown, number>) {
    if (value === null) return null;
    return <StatusBadge color={value > 0 ? 'success' : 'danger'}>{value}</StatusBadge>;
}
```

Read the [package reference](https://halogenhq.dev/docs/0.x/shared/javascript-react), the [custom component guide](https://halogenhq.dev/docs/0.x/shared/custom-components) and the [theme guide](https://halogenhq.dev/docs/0.x/shared/themes).

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
