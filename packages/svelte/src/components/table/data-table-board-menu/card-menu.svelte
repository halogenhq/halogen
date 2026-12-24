<script lang="ts">
    import type { ActionGroup } from '@halogenhq/core';
    import type { BoardLane } from '@halogenhq/core/board';
    import type { RowState } from '@/components/table/data-table-cells';
    import { DropdownMenu, DropdownMenuContent } from '@/components/ui/dropdown-menu';
    import CardMenuItems from './card-menu-items.svelte';
    import type { CardMenuController, CardTarget } from './controller';

    // One menu for the board, which each card's trigger opens on its own record: its actions, and what a drag does for a
    // user who can't drag.
    let {
        cards,
        controller,
        sheet,
        actions,
        lanes,
        laneOf,
        canMove,
        onMove,
    }: {
        controller: CardMenuController;
        // A phone's window shows it as a bottom sheet, where the columns take the menu's place.
        sheet: boolean;
        cards: Map<string, RowState>;
        // Every action of a record.
        actions: ActionGroup;
        // Every column, those that a filter hides too.
        lanes: BoardLane[];
        laneOf: (state: RowState) => string;
        canMove: (state: RowState) => boolean;
        onMove: (key: string, to: string) => void;
    } = $props();

    function opened(payload: unknown) {
        const target = payload as CardTarget | undefined;
        const row = target && cards.get(target.key);
        return row && { state: row, trigger: target.trigger };
    }
</script>

<DropdownMenu {controller} presentation={sheet ? 'sheet' : 'popover'}>
    <DropdownMenuContent class="responsive-dialog data-[presentation=popover]:w-max! text-start" align="end">
        {#snippet children(menu)}
            {@const target = opened(menu.payload)}
            {#if target}
                <CardMenuItems {...target} {sheet} {actions} {lanes} {laneOf} {canMove} {onMove} />
            {/if}
        {/snippet}
    </DropdownMenuContent>
</DropdownMenu>
