<script lang="ts">
    import { colorClass, type ActionGroup } from '@halogenhq/core';
    import type { BoardLane } from '@halogenhq/core/board';
    import { isSelecting } from '@halogenhq/core/table';
    import { RowMenuItems } from '@/components/actions/record-actions';
    import Icon from '@/components/icon.svelte';
    import { useRows, type RowState } from '@/components/table/data-table-cells';
    import {
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuRadioGroup,
        DropdownMenuRadioItem,
        DropdownMenuSeparator,
        DropdownMenuSub,
        DropdownMenuSubContent,
        DropdownMenuSubTrigger,
    } from '@/components/ui/dropdown-menu';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import type { CardTarget } from './controller';

    let {
        state: row,
        canMove,
        trigger,
        sheet,
        actions,
        lanes,
        laneOf,
        onMove,
    }: {
        state: RowState;
        trigger: CardTarget['trigger'];
        sheet: boolean;
        actions: ActionGroup;
        lanes: BoardLane[];
        laneOf: (state: RowState) => string;
        canMove: (state: RowState) => boolean;
        onMove: (key: string, to: string) => void;
    } = $props();

    const rows = useRows();
    const t = useTranslator();
    const hasActions = $derived(Object.keys(row.actions).length > 0);
    // Once a card is selected, each has its checkbox.
    const selects = $derived(
        row.canSelect && matchMedia('(pointer: coarse)').matches && !isSelecting(rows.selection.getSnapshot()),
    );
    const moves = $derived(canMove(row));
</script>

{#if selects || moves}
    <DropdownMenuGroup>
        {#if selects}
            <DropdownMenuItem onSelect={() => rows.selection.toggleRow(row.key)}>
                {t('table.board.select')}
            </DropdownMenuItem>
        {/if}
        {#if moves}
            <DropdownMenuSub>
                <DropdownMenuSubTrigger class={cn(sheet && 'data-open:[&>svg]:rotate-90!')}>
                    {t('table.board.move_to')}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent
                    class="responsive-dialog data-[presentation=sheet]:p-0 data-[presentation=sheet]:shadow-none data-[presentation=sheet]:ring-0"
                >
                    <DropdownMenuRadioGroup bind:value={() => laneOf(row), (to) => onMove(row.key, String(to))}>
                        {#each lanes as lane (lane.key)}
                            <DropdownMenuRadioItem value={lane.key} closeOnSelect>
                                {#if lane.icon}
                                    <Icon
                                        class={cn('size-4 shrink-0', colorClass(lane.color ?? 'gray', 'text'))}
                                        name={lane.icon}
                                        aria-hidden="true"
                                    />
                                {/if}
                                {lane.label ?? t('table.board.blank')}
                            </DropdownMenuRadioItem>
                        {/each}
                    </DropdownMenuRadioGroup>
                </DropdownMenuSubContent>
            </DropdownMenuSub>
        {/if}
    </DropdownMenuGroup>
{/if}
{#if hasActions && (selects || moves)}
    <DropdownMenuSeparator />
{/if}
{#if hasActions}
    <RowMenuItems {...rows.actionsOf(row)} group={actions} {trigger} />
{/if}
