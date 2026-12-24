# @halogenhq/vue

[![npm](https://img.shields.io/npm/v/@halogenhq/vue)](https://www.npmjs.com/package/@halogenhq/vue) [![Docs](https://img.shields.io/badge/docs-halogenhq.dev-blue)](https://halogenhq.dev/rust/docs/0.x/customization/panel-controls)

Vue renderer for Halogen, open-source admin panels for Laravel.

This package draws Halogen's Inertia pages, forms, tables, actions and widgets with Vue. Each backend's renderer package embeds its prebuilt bundle. Install the npm package to build an application theme, or components that use the panel's own patterns.

## Install

```shell
npm install --save-dev @halogenhq/core @halogenhq/vue
```

Keep both packages on the same Halogen release as your backend.

## Example

Draw a custom column that shows the stock with the panel's status badge:

```vue
<script setup lang="ts">
import type { CustomColumnProps } from '@halogenhq/core';
import { StatusBadge } from '@halogenhq/vue';

defineProps<CustomColumnProps<unknown, number>>();
</script>

<template>
    <StatusBadge v-if="value !== null" :color="value > 0 ? 'success' : 'danger'">{{ value }}</StatusBadge>
</template>
```

Vue's compiler reads the types of the props with TypeScript 5 or 6, which npm installs beside the package.

Read about the controls in [Rust](https://halogenhq.dev/rust/docs/0.x/customization/panel-controls), [Go](https://halogenhq.dev/go/docs/0.x/customization/panel-controls) and [PHP](https://halogenhq.dev/php/docs/0.x/customization/panel-controls). See how to draw a custom component in [Rust](https://halogenhq.dev/rust/docs/0.x/customization/custom-components#draw) and [Go](https://halogenhq.dev/go/docs/0.x/customization/custom-components#draw), or style the panel in [Rust](https://halogenhq.dev/rust/docs/0.x/customization/themes#style) and [Go](https://halogenhq.dev/go/docs/0.x/customization/themes#style).

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md).
