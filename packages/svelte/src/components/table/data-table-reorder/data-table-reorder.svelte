<script lang="ts">
    import {
        afterVisits,
        keepPageOnRefusal,
        resourceCacheTag,
        withRecordOrder,
        type Resource,
        type ResourceRecord,
    } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { setContext, type Snippet } from 'svelte';
    import { SortableList } from '@/components/fields/sortable';
    import { ROW_MOVES } from '@/components/table/data-table-cells';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';
    import { TableBody } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import ReorderRow from './reorder-row.svelte';
    import RowMoves from './row-moves.svelte';

    let {
        resource,
        base,
        rows,
        tint,
        stateOf,
        instructions,
        cells,
        class: className,
    }: {
        class?: string;
        resource: Resource;
        base: string;
        rows: ListRow[];
        // A record's own colour, over the opaque row that moves.
        tint: (row: ListRow) => string | undefined;
        stateOf: RowStateOf;
        instructions: string;
        cells: Snippet<[ListRow]>;
    } = $props();

    const t = useTranslator();
    setContext(ROW_MOVES, RowMoves);
    const byKey = $derived(new Map(rows.map((row) => [row.id, row])));

    // One write at a time, so two quick drops can't land out of order.
    const reorder = (keys: string[], key: string) =>
        void afterVisits().then(() =>
            router.post(
                `${base}/reorderings`,
                { keys, key },
                {
                    preserveScroll: true,
                    preserveState: true,
                    invalidateCacheTags: resourceCacheTag(resource.slug),
                    optimistic: (props) =>
                        props.records
                            ? {
                                  records: withRecordOrder(
                                      props.records as { data: ResourceRecord[] },
                                      resource.recordRouteKeyName,
                                      keys,
                                  ),
                              }
                            : undefined,
                    onHttpException: keepPageOnRefusal(t, toast),
                },
            ),
        );
</script>

<SortableList class={className} keys={rows.map((row) => row.id)} onReorder={reorder}>
    {#snippet render({ props, state, children })}
        <TableBody {...props}>{@render children?.(state)}</TableBody>
    {/snippet}
    {#snippet children(order)}
        {#each order.flatMap((key) => byKey.get(key) ?? []) as row (row.id)}
            <ReorderRow state={stateOf(row)} {instructions} tint={tint(row)}>
                {@render cells(row)}
            </ReorderRow>
        {/each}
    {/snippet}
</SortableList>
