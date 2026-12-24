<script lang="ts">
    import {
        isBuiltin,
        placement,
        shownComponents,
        type ColumnSpan,
        type Component,
        type Operation,
    } from '@halogenhq/core';
    import { gridItem, type PerSize } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import FormSkeletonFields from './form-skeleton-fields.svelte';
    import FormSkeletonItem from './form-skeleton-item.svelte';

    let {
        components,
        operation,
        columns,
        fallback,
    }: { components: Component[]; operation: Operation; columns: PerSize<number>; fallback: ColumnSpan } = $props();
    const cells = $derived(
        shownComponents(components, operation)
            .filter(
                (component) =>
                    !('visibleWhen' in component || 'hiddenWhen' in component || component.component === 'Hidden'),
            )
            .map((component) => ({
                component,
                ...gridItem(columns, isBuiltin(component) ? placement(component) : component, fallback),
            })),
    );
</script>

<GridLayout {columns}>
    {#each cells as { component, className, style }, index (index)}
        <div class={cn('min-w-0', className)} style={style && styleOf(style)}>
            <FormSkeletonItem {component} {operation} {columns}>
                {#snippet fields(layout)}<FormSkeletonFields {operation} {...layout} />{/snippet}
            </FormSkeletonItem>
        </div>
    {/each}
</GridLayout>
