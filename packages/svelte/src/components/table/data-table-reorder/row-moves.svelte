<script lang="ts">
    import { SortableMove } from '@/components/fields/sortable';
    import type { RowState } from '@/components/table/data-table-cells';
    import RowMovesMenu from '@/components/table/row-moves-menu.svelte';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';

    let { row }: { row: RowState } = $props();
    const t = useTranslator();
</script>

<RowMovesMenu title={row.title}>
    {#each [-1, 1] as by (by)}
        <SortableMove value={row.key} {by}>
            {#snippet render({ props, state })}
                <DropdownMenuItem {...props} disabled={state.disabled}>
                    {t(by < 0 ? 'table.reorder.move_up' : 'table.reorder.move_down')}
                </DropdownMenuItem>
            {/snippet}
        </SortableMove>
    {/each}
</RowMovesMenu>
