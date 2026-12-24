<script lang="ts">
    import {
        recordTitle,
        withRecordOrder,
        type Board,
        type BoardColumnRecords,
        type Column,
        type Records,
        type Resource,
        type TableQuery,
    } from '@halogenhq/core';
    import {
        board as boardPrimitive,
        boardLanes,
        boardMessage,
        filteredLanes,
        laneOf,
        leavesList,
        movedOrder,
        withMovedCard,
        type BoardMove,
        type BoardOptions,
    } from '@halogenhq/core/board';
    import { isSelecting, type ListParams } from '@halogenhq/core/table';
    import { Part, usePart, usePrimitive } from '@ui-sdk/svelte/primitive';
    import CardMenu from '@/components/table/data-table-board-menu/card-menu.svelte';
    import { createCardMenu } from '@/components/table/data-table-board-menu/controller';
    import { useRows, type RowState } from '@/components/table/data-table-cells';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useRecordWrite } from '@/lib/use-record-write.svelte';
    import { useNavigation } from '@/lib/use-row-navigation.svelte';
    import BoardItem from './board-item.svelte';
    import BoardLane from './board-lane.svelte';
    import { tellLeft } from './flash';
    import { provideBoard } from './parts';

    type PageProps = { records: Records; boardColumns?: BoardColumnRecords[] | null };

    // A list's records in columns by the value of one of theirs, whose cards the user moves between them.
    let {
        resource,
        base,
        board,
        columns,
        records,
        query,
        cards,
        shownColumns,
        ordered,
        isOnCard,
        linkColumn,
        loading,
        narrow,
        onVisit,
    }: {
        // On the list's card, whose edge the columns keep clear of.
        isOnCard?: boolean;
        resource: Resource;
        // The resource's address, which a reorder writes under.
        base: string;
        board: Board;
        columns: BoardColumnRecords[];
        records: Records;
        query: TableQuery;
        cards: RowState[];
        // The shown columns, which a card lists, and the one whose value links its record.
        shownColumns: Column[];
        linkColumn: string | undefined;
        loading: boolean;
        // A phone's window, where a card's menu opens as a bottom sheet.
        narrow: boolean;
        // Whether the cards of a column change places, which writes the table's own order.
        ordered: boolean;
        onVisit: (changes: ListParams) => void;
    } = $props();

    const t = useTranslator();
    const rows = useRows();
    const write = useRecordWrite(() => resource);
    const id = $props.id();
    const instructions = `${id}-instructions`;
    useNavigation('cards');

    const lanes = $derived(boardLanes(board, columns));
    const shownLanes = $derived(filteredLanes(lanes, board, resource.table.filters, query.filters));
    const actions = $derived({ group: resource.table.recordActions });
    const controller = createCardMenu();
    const lists = $derived.by(() => {
        const keys: Record<string, string[]> = Object.fromEntries(columns.map(({ value }) => [value ?? '', []]));
        for (const { key, record } of cards) keys[laneOf(board, record)]?.push(key);
        return keys;
    });
    const byKey = $derived(new Map(cards.map((state) => [state.key, state])));
    // The column says what the badge of the same value would.
    const cardColumns = $derived(shownColumns.filter((column) => column.name !== board.column));
    const selects = $derived(cards.some(({ canSelect }) => canSelect));
    const selecting = $derived(isSelecting(rows.selected));
    const canEdit = (state: RowState) => rows.edit(state, board.column) !== null;

    function move(moved: BoardMove) {
        const state = byKey.get(moved.key);
        if (!state) return;
        const keyName = resource.recordRouteKeyName;
        if (moved.from === moved.to) {
            const keys = movedOrder(records.data, keyName, moved);
            write({
                method: 'post',
                url: `${base}/reorderings`,
                data: () => ({ keys }),
                optimistic: (props) => ({ records: withRecordOrder(props.records as Records, keyName, keys) }),
            });
            return;
        }
        const edit = rows.edit(state, board.column);
        if (!edit) return;
        write({
            method: 'patch',
            url: edit.url,
            data: () => ({ value: moved.to === '' ? null : moved.to, version: edit.version() ?? null }),
            optimistic: (props) => {
                const next = withMovedCard(props as unknown as PageProps, board, keyName, moved);
                return { records: next.records, boardColumns: next.boardColumns };
            },
            onAnswer: (page) => {
                if (!leavesList(page.props as unknown as PageProps, board, keyName, moved)) return;
                const label = recordTitle(resource, state.record);
                const column = lanes.find(({ key }) => key === moved.to)?.label ?? t('table.board.blank');
                tellLeft(page.flash, label, t('table.board.left_list', { label, column }));
            },
        });
    }

    const options = $derived.by((): BoardOptions => {
        const say = boardMessage(t, ordered);
        return {
            value: lists,
            onMove: move,
            ordered,
            onCardToggle: (key) => {
                if (byKey.get(key)?.canSelect) rows.selection.toggleRow(key);
            },
            // A column that a filter hides has no element to name it.
            message: ({ list, ...message }) =>
                say({ ...message, list: lanes.find(({ key }) => key === list)?.label ?? list }),
        };
    });
    const handle = usePrimitive(boardPrimitive, () => ({ ...options, id }));
    provideBoard(handle);
    const root = usePart(handle, 'root');
    // The menu gives the focus back to the card first, which keeps it as it moves.
    const moveTo = (key: string, to: string) => void requestAnimationFrame(() => handle.api.transfer.move(key, to, 0));
</script>

<div
    class={cn('group/board flex min-w-0 flex-col gap-2', isOnCard && 'px-4 pb-4')}
    data-selecting={selecting ? '' : undefined}
>
    <span id={instructions} hidden>
        {t(ordered ? 'table.board.instructions' : 'table.board.instructions_unordered')}
    </span>
    <!-- Under a wide list too, the columns run to the card's edge. -->
    <Part
        tag="div"
        part={root}
        props={{
            class: cn(
                'flex min-h-72 items-stretch gap-3 overflow-x-auto pb-2 max-sm:-mx-4 max-sm:snap-x max-sm:snap-proximity max-sm:has-data-dragging:snap-none max-sm:scroll-px-4 max-sm:px-4',
                isOnCard && '-mx-4 scroll-px-4 px-4',
                loading && 'opacity-60 transition-opacity duration-100',
            ),
            role: 'group',
            'aria-label': resource.table.heading ?? resource.navigationLabel,
            'aria-busy': loading,
            children: columnsOfCards,
        }}
    />
</div>

{#snippet columnsOfCards()}
    {#each shownLanes as lane (lane.key)}
        <BoardLane {lane} shown={lists[lane.key]?.length ?? 0} {selects} {resource} {query} {loading} {onVisit}>
            {#each root.state.lists[lane.key] ?? [] as key, index (key)}
                {@const row = byKey.get(key)}
                {#if row}
                    <BoardItem
                        state={row}
                        column={lane.key}
                        {index}
                        label={recordTitle(resource, row.record)}
                        isFixed={!canEdit(row)}
                        {ordered}
                        factsId={`${id}-facts-${key}`}
                        {instructions}
                        {controller}
                        columns={cardColumns}
                        {linkColumn}
                    />
                {/if}
            {/each}
        </BoardLane>
    {/each}
    <CardMenu
        {controller}
        sheet={narrow}
        cards={byKey}
        {actions}
        {lanes}
        laneOf={(state) => laneOf(board, state.record)}
        canMove={canEdit}
        onMove={moveTo}
    />
{/snippet}
