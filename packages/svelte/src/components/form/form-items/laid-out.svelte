<script lang="ts">
    import type { Component, ResponsiveCount } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import type { FormContext } from '@/components/form/form-field';
    import FormItems from './items.svelte';

    // In the form's columns unless they have their own.
    let {
        components,
        columns,
        context,
        toggleRows,
    }: {
        components: Component[];
        columns?: ResponsiveCount;
        context: FormContext;
        toggleRows?: boolean;
    } = $props();
    const own = $derived(columns && Object.keys(columns).length > 0 ? gridColumns(columns) : undefined);
</script>

<GridLayout columns={own ?? context.columns}>
    <FormItems {components} columns={own ?? context.columns} fallback={own ? 1 : 'full'} {context} {toggleRows} />
</GridLayout>
