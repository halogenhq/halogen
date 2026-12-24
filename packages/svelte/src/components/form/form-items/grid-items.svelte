<script lang="ts">
    import type { Component } from '@halogenhq/core';
    import type { PerSize } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import type { FormContext } from '@/components/form/form-field';
    import FormItems from './items.svelte';

    // In a grid of their own columns, one column each.
    let { components, columns, context }: { components: Component[]; columns: PerSize<number>; context: FormContext } =
        $props();
</script>

<GridLayout {columns}><FormItems {components} {columns} fallback={1} {context} /></GridLayout>
