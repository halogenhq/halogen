<script module lang="ts">
    // A card's facts sit closer than its sections.
    const FACTS = 'gap-x-3 gap-y-4';
</script>

<script lang="ts">
    import type { Component, ResponsiveCount } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import { cn } from '@/lib/cn';
    import type { InfolistContext } from './context';
    import InfolistItems from './infolist-items.svelte';

    // A section's, a tab's and a step's components are laid out in the infolist's columns unless they set their own, and
    // those of a grid, a group or a fieldset in its own (`isOwn`), a single one by default.
    let {
        components,
        columns,
        isOwn = false,
        context,
    }: {
        components: Component[];
        columns?: ResponsiveCount | null;
        isOwn?: boolean;
        context: InfolistContext;
    } = $props();
    const own = $derived(
        isOwn || (columns && Object.keys(columns).length > 0) ? gridColumns(columns ?? {}) : undefined,
    );
</script>

<GridLayout columns={own ?? context.columns} class={cn(context.nested && FACTS)}>
    <InfolistItems {components} columns={own ?? context.columns} fallback={own ? 1 : 'full'} {context} />
</GridLayout>
