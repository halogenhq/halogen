<script lang="ts">
    import type { RowState } from '@/components/table/data-table-cells';
    import RowMovesMenu from '@/components/table/row-moves-menu.svelte';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { parts, useNesting } from './parts';

    let { row }: { row: RowState } = $props();
    const t = useTranslator();
    const nesting = useNesting();

    const BESIDE = [
        { to: 'up', label: 'table.reorder.move_up' },
        { to: 'down', label: 'table.reorder.move_down' },
    ] as const;
    // Offered with the row that it goes under or leaves alone.
    const NEST = [
        { to: 'in', label: 'table.tree.move_under' },
        { to: 'out', label: 'table.tree.move_out' },
    ] as const;
</script>

{#if !row.tree?.isParentHidden}
    <RowMovesMenu title={row.title}>
        {#each BESIDE as { to, label } (to)}
            <parts.Move value={row.key} {to}>
                {#snippet render({ props, state })}
                    <DropdownMenuItem {...props} disabled={state.disabled}>{t(label)}</DropdownMenuItem>
                {/snippet}
            </parts.Move>
        {/each}
        {#if nesting.allows(row)}
            {#each NEST as { to, label } (to)}
                <parts.Move value={row.key} {to}>
                    {#snippet render({ props, state })}
                        {#if state.around !== undefined}
                            <DropdownMenuItem {...props}>
                                {t(label, { parent: nesting.titleOf(state.around) })}
                            </DropdownMenuItem>
                        {/if}
                    {/snippet}
                </parts.Move>
            {/each}
        {/if}
    </RowMovesMenu>
{/if}
