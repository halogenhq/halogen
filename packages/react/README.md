# @halogenhq/react

[![npm](https://img.shields.io/npm/v/@halogenhq/react)](https://www.npmjs.com/package/@halogenhq/react) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/docs/main/shared/javascript-react)

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package renders Halogen's Inertia pages, forms, tables, actions and widgets with React. The backend renderer packages embed its prebuilt bundle. Install the npm package when building application themes or frontend components.

## Install

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

Keep these packages on the same Halogen release as your backend.

## Example

Draw a custom stock column inside a Halogen table:

```tsx
import type { CustomColumnProps } from '@halogenhq/core';
import { Badge } from '@halogenhq/react';

export default function StockLevel({ value }: CustomColumnProps) {
    return <Badge variant="outline">{String(value ?? '')}</Badge>;
}
```

Read the [package reference](https://halogenhq.dev/docs/main/shared/javascript-react), [custom component guide](https://halogenhq.dev/docs/main/shared/custom-components) and [theme guide](https://halogenhq.dev/docs/main/shared/themes).

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
