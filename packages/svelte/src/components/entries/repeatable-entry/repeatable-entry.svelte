<script lang="ts">
    import { isObject, type EntryStates, type RepeatableEntry } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import { cn } from '@/lib/cn';
    import RepeatableTable from './repeatable-table.svelte';
    import type { EntrySchema } from './schema';

    // Each item shows the entry's `children` with its values in `columns` columns: a card of its own, or inside a card
    // (`nested`), a row between hairlines, since a card never holds another. The items stack, or lie in a grid of
    // `grid` columns, each under a hairline inside a card, and lose their card or hairlines when `contained` is
    // `false`. With `table`, the items are the rows of a table whose columns head the children, one cell each. Without
    // an item it shows its `placeholder`.
    let {
        component,
        value,
        nested,
        schema,
    }: { component: RepeatableEntry; value: unknown; nested?: boolean; schema: EntrySchema } = $props();

    const isEntryStates = (item: unknown): item is EntryStates => isObject(item) && isObject(item.values);

    const items = $derived(Array.isArray(value) ? value.filter(isEntryStates) : []);
    const columns = $derived(gridColumns(component.columns));
    const layout = $derived.by(() => {
        const contained = component.contained !== false;
        // First and last items only mark the outside edges in a single column.
        const grid = Object.values(component.grid ?? {}).some((count) => count > 1);
        const gap = nested && contained && !grid ? 'gap-y-0' : contained ? 'gap-3' : 'gap-6';
        if (!contained) return { gap, frame: undefined };
        if (!nested) return { gap, frame: 'rounded-lg border p-4' };
        return { gap, frame: grid ? 'border-t pt-3' : 'border-b py-3 first:pt-0 last:border-b-0 last:pb-0' };
    });
</script>

{#if items.length === 0}
    <p class="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>
{:else if component.table?.length}
    <RepeatableTable {component} {items} {schema} />
{:else}
    <GridLayout columns={gridColumns(component.grid ?? {})} class={layout.gap}>
        {#each items as item, index (index)}
            <div class={cn('min-w-0', layout.frame)}>{@render schema(component.children, columns, item, index)}</div>
        {/each}
    </GridLayout>
{/if}
