<script lang="ts">
    import { recordTitle, type RecordParents, type Records, type RecordVersions, type Resource } from '@halogenhq/core';
    import { recordMove, withRecordMove, type RowRules } from '@halogenhq/core/table';
    import { drawnRows, treeRowsOf, treeSortableMessage, type TreeMoveDetails } from '@halogenhq/core/tree-sortable';
    import { setContext } from 'svelte';
    import { ROW_MOVES } from '@/components/table/data-table-cells';
    import type { CellLayout } from '@/components/table/data-table-grid/cell-styles';
    import type { RecordNesting } from '@/components/table/use-record-tree.svelte';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';
    import { TableBody } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useRecordWrite } from '@/lib/use-record-write.svelte';
    import { parts, provideNesting } from './parts';
    import RowMoves from './row-moves.svelte';
    import TreeRow from './tree-row.svelte';

    let {
        resource,
        base,
        rules,
        versions,
        rows,
        nesting,
        layout,
        tint,
        stateOf,
        instructions,
        class: className,
    }: {
        resource: Resource;
        base: string;
        rules: RowRules;
        versions: RecordVersions;
        // Those of the closed branches too, which move with their own.
        rows: ListRow[];
        nesting: RecordNesting;
        layout: CellLayout;
        // A record's own colour, over the opaque row that moves.
        tint: (row: ListRow) => string | undefined;
        stateOf: RowStateOf;
        instructions: string;
        class?: string;
    } = $props();

    const t = useTranslator();
    const write = useRecordWrite(() => resource);
    const phone = useIsBelow(() => 'sm');
    const byKey = $derived(new Map(rows.map((row) => [row.id, row])));
    const value = $derived(treeRowsOf(nesting.tree));
    const message = $derived(treeSortableMessage(t));

    const titleOf = (key: string) => recordTitle(resource, byKey.get(key)!.original);
    setContext(ROW_MOVES, RowMoves);
    provideNesting({ allows: (row) => rules.allows(row.record, 'update'), titleOf });

    function move(details: TreeMoveDetails) {
        const { key, parent } = details;
        const record = byKey.get(key)!.original;
        if (parent !== (nesting.parents[key] ?? null) && !rules.allows(record, 'update')) {
            details.cancel();
            void toast({ status: 'danger', title: t('table.tree.refused', { title: titleOf(key) }) });
            return;
        }
        const place = recordMove(nesting.tree, details);
        // The row would go out of sight under a closed one.
        if (parent !== null) nesting.toggle(parent, true);
        write({
            method: 'post',
            url: `${base}/reorderings`,
            data: () => ({ ...place, ...(versions[key] !== undefined && { version: versions[key] }) }),
            optimistic: ({ records, recordParents }) =>
                records && recordParents
                    ? withRecordMove(
                          records as Records,
                          recordParents as RecordParents,
                          resource.recordRouteKeyName,
                          place,
                      )
                    : {},
        });
    }
</script>

<parts.Root
    class={className}
    {value}
    maxDepth={resource.table.tree?.maxDepth ?? undefined}
    indent={phone.current ? 16 : 24}
    {message}
    onValueChange={(_, details) => move(details)}
>
    {#snippet render({ props, state, children })}
        <TableBody {...props}>{@render children?.(state)}</TableBody>
    {/snippet}
    {#snippet children(state)}
        {#each drawnRows(state.rows, nesting.closed, state.moving).flatMap(({ key, depth }) => {
            const row = byKey.get(key);
            return row ? { row, depth } : [];
        }) as { row, depth } (row.id)}
            <TreeRow
                {row}
                state={stateOf(row)}
                level={depth + 1}
                fixed={nesting.tree.hidden.has(row.id)}
                {layout}
                {instructions}
                tint={tint(row)}
            />
        {/each}
    {/snippet}
</parts.Root>
