<script lang="ts">
    import { RowActions } from '@/components/actions/record-actions';
    import { RenderHook } from '@/components/render-hook';
    import { getContext } from 'svelte';
    import { ROW_MOVES, useRow, useRows, type RowMoves } from './context';

    // `inline` on a card's first line, which its triggers keep to, and `primary` and `menu` where a card holds them apart.
    let { place }: { place?: 'inline' | 'primary' | 'menu' } = $props();
    const rows = useRows();
    const row = useRow();
    const Moves = getContext<RowMoves | undefined>(ROW_MOVES);
</script>

{#if Moves}
    <Moves row={row()} />
{:else if rows.hasHooks && place !== 'primary'}
    <div class="flex items-center justify-end gap-2">
        <RenderHook hook="tableRecordActionsBefore" recordKey={row().key} />
        <RowActions
            {...rows.actionsOf(row())}
            view="link"
            slots={rows.slots}
            reserved={rows.reserved}
            inline={place === 'inline'}
            only={place === 'menu' ? place : undefined}
        />
        <RenderHook hook="tableRecordActionsAfter" recordKey={row().key} />
    </div>
{:else}
    <RowActions
        {...rows.actionsOf(row())}
        view="link"
        slots={rows.slots}
        reserved={rows.reserved}
        inline={place === 'inline'}
        only={place === 'primary' || place === 'menu' ? place : undefined}
    />
{/if}
