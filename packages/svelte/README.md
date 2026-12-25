# @halogenhq/svelte

[![npm](https://img.shields.io/npm/v/@halogenhq/svelte)](https://www.npmjs.com/package/@halogenhq/svelte)

The Svelte components of [Halogen](https://halogenhq.dev), open-source admin panels for Laravel.

You don't need this package to run a panel. Install it to write your own columns, fields and widgets with the panel's components, or to build a theme.

## Install

```shell
npm install --save-dev @halogenhq/core @halogenhq/svelte
```

Use the same version as your Halogen package.

## A custom column

This column shows a product's stock with the panel's badge:

```svelte
<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';
    import { StatusBadge } from '@halogenhq/svelte';

    let { value }: CustomColumnProps<unknown, number> = $props();
</script>

{#if value !== null}
    <StatusBadge color={value > 0 ? 'success' : 'danger'}>{value}</StatusBadge>
{/if}
```

## Documentation

|                          | PHP                                                                        | Rust                                                                        | Go                                                                      |
| ------------------------ | -------------------------------------------------------------------------- | --------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Write a component        | [PHP](https://halogenhq.dev/php/docs/main/customization/custom-components) | [Rust](https://halogenhq.dev/rust/docs/0.x/customization/custom-components) | [Go](https://halogenhq.dev/go/docs/0.x/customization/custom-components) |
| Use the panel's controls | [PHP](https://halogenhq.dev/php/docs/main/customization/panel-controls)    | [Rust](https://halogenhq.dev/rust/docs/main/customization/panel-controls)   | [Go](https://halogenhq.dev/go/docs/main/customization/panel-controls)   |
| Build a theme            | [PHP](https://halogenhq.dev/php/docs/main/customization/themes)            | [Rust](https://halogenhq.dev/rust/docs/0.x/customization/themes)            | [Go](https://halogenhq.dev/go/docs/0.x/customization/themes)            |

## License

[MIT](https://github.com/halogenhq/halogen/blob/main/LICENSE.md)
