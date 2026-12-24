<script lang="ts">
    import type { Component, ResponsiveCount } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import type { FormContext } from '@/components/form/form-field';
    import GridItems from './grid-items.svelte';

    let { components, columns, context }: { components: Component[]; columns?: ResponsiveCount; context: FormContext } =
        $props();
    const own = $derived(gridColumns(columns ?? {}));
</script>

<GridItems {components} columns={own} {context} />
