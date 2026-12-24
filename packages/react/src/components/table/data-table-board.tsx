import {
    colorClass,
    recordTitle,
    withRecordOrder,
    type Board,
    type BoardColumnRecords,
    type Column,
    type Flash,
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
    type BoardLane,
    type BoardMove,
} from '@halogenhq/core/board';
import { cappedCount, type ListParams } from '@halogenhq/core/table';
import { createParts, usePart, usePrimitive } from '@ui-sdk/react/primitive';
import { GripVerticalIcon } from 'lucide-react';
import { use, useCallback, useEffect, useEffectEvent, useId, useMemo, useRef, useState, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { BoardCard } from '@/components/table/data-table-board-card';
import { CardMenu, CardMenuTrigger, createCardMenu } from '@/components/table/data-table-board-menu';
import { RowsContext, type RowState } from '@/components/table/data-table-cells';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { isSelecting } from '@/components/table/selection-strip';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { useRecordWrite } from '@/hooks/use-record-write';
import { useNavigation } from '@/hooks/use-row-navigation';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(boardPrimitive, { column: 'div', item: 'div', handle: 'button' });

type PageProps = { records: Records; boardColumns?: BoardColumnRecords[] | null };

type Props = {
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
};

// A list's records in columns by the value of one of theirs, whose cards the user moves between them.
export function DataTableBoard({
    isOnCard = false,
    resource,
    base,
    board,
    columns,
    records,
    query,
    cards,
    shownColumns,
    linkColumn,
    loading,
    narrow,
    ordered,
    onVisit,
}: Props) {
    const t = useTranslator();
    const rows = use(RowsContext)!;
    const write = useRecordWrite(resource);
    const instructions = useId();
    const facts = useId();
    useNavigation('cards');
    const lanes = boardLanes(board, columns);
    const shownLanes = filteredLanes(lanes, board, resource.table.filters, query.filters);
    const actions = useMemo(() => ({ group: resource.table.recordActions }), [resource.table.recordActions]);
    const [controller] = useState(createCardMenu);
    const lists = useMemo(() => {
        const keys: Record<string, string[]> = Object.fromEntries(columns.map(({ value }) => [value ?? '', []]));
        for (const { key, record } of cards) keys[laneOf(board, record)]?.push(key);
        return keys;
    }, [columns, cards, board]);
    const byKey = new Map(cards.map((state) => [state.key, state]));
    // The column says what the badge of the same value would.
    const cardColumns = useMemo(
        () => shownColumns.filter((column) => column.name !== board.column),
        [shownColumns, board.column],
    );
    const editOf = (state: RowState) => rows.edit(state, board.column);
    const canMove = useCallback(
        (state: RowState) => ordered || rows.edit(state, board.column) !== null,
        [ordered, rows, board.column],
    );
    const handle = useCallback(
        (state: RowState) =>
            canMove(state) && (
                <BoardHandle
                    value={state.key}
                    label={recordTitle(resource, state.record)}
                    instructions={instructions}
                />
            ),
        [canMove, resource, instructions],
    );

    const menuTrigger = useCallback(
        (state: RowState) =>
            (Object.keys(state.actions).length > 0 || state.canSelect || rows.edit(state, board.column) !== null) && (
                <CardMenuTrigger
                    state={state}
                    controller={controller}
                    selectsOnly={Object.keys(state.actions).length === 0 && rows.edit(state, board.column) === null}
                />
            ),
        [rows, board.column, controller],
    );

    const move = (moved: BoardMove) => {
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
        const edit = editOf(state);
        if (!edit) return;
        write({
            method: 'patch',
            url: edit.url,
            data: () => ({ value: moved.to === '' ? null : moved.to, version: edit.version() ?? null }),
            optimistic: (props) => {
                const { records, boardColumns } = withMovedCard(props as unknown as PageProps, board, keyName, moved);
                return { records, boardColumns };
            },
            onAnswer: (page) => {
                if (!leavesList(page.props as unknown as PageProps, board, keyName, moved)) return;
                const label = recordTitle(resource, state.record);
                const column = lanes.find(({ key }) => key === moved.to)?.label ?? t('table.board.blank');
                tellLeft(page.flash, label, t('table.board.left_list', { label, column }));
            },
        });
    };

    const say = boardMessage(t, ordered);
    const handled = usePrimitive(boardPrimitive, {
        value: lists,
        onMove: move,
        ordered,
        onCardToggle: (key) => byKey.get(key)?.canSelect && rows.selection.toggleRow(key),
        // A column that a filter hides has no element to name it.
        message: ({ list, ...message }) =>
            say({ ...message, list: lanes.find(({ key }) => key === list)?.label ?? list }),
    });
    // The menu gives the focus back to the card first, which keeps it as it moves.
    const moveTo = (key: string, to: string) => void requestAnimationFrame(() => handled.api.transfer.move(key, to, 0));
    const lanesAndMenu = usePart(
        handled,
        'root',
        {},
        {
            role: 'group',
            'aria-label': resource.table.heading ?? resource.navigationLabel,
            'aria-busy': loading,
            className: cn(
                'flex min-h-72 items-stretch gap-3 overflow-x-auto pb-2 max-sm:-mx-4 max-sm:snap-x max-sm:snap-proximity max-sm:has-data-dragging:snap-none max-sm:scroll-px-4 max-sm:px-4',
                // Under a wide list too, the columns run to the card's edge.
                isOnCard && '-mx-4 scroll-px-4 px-4',
                loading && 'opacity-60 transition-opacity duration-100',
            ),
            children: ({ lists: shown }: { lists: Record<string, string[]> }) => (
                <>
                    {shownLanes.map((lane) => (
                        <Lane
                            key={lane.key}
                            lane={lane}
                            shown={lists[lane.key].length}
                            selects={cards.some(({ canSelect }) => canSelect)}
                            resource={resource}
                            query={query}
                            loading={loading}
                            onVisit={onVisit}
                        >
                            {(shown[lane.key] ?? []).map((key, index) => {
                                const state = byKey.get(key);
                                if (!state) return null;
                                const movable = canMove(state);
                                const label = recordTitle(resource, state.record);
                                return (
                                    <WithSnapshot
                                        key={key}
                                        source={rows.selection}
                                        select={({ keys }) => keys.has(key)}
                                    >
                                        {(selected) => (
                                            <parts.Item
                                                value={key}
                                                column={lane.key}
                                                index={index}
                                                label={label}
                                                disabled={!movable}
                                                fixed={editOf(state) === null}
                                                data-record-row={key}
                                                aria-label={label}
                                                aria-describedby={`${facts}-${key}`}
                                                aria-rowindex={index + 1}
                                                aria-selected={state.canSelect ? selected : undefined}
                                                className={cn(
                                                    'rounded-lg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-ring data-dragging:opacity-40 data-drag-preview:opacity-100 data-drag-preview:shadow-lg data-moving:outline-2 data-moving:outline-offset-1 data-moving:outline-ring',
                                                    movable && 'pointer-fine:cursor-grab pointer-fine:select-none',
                                                )}
                                            >
                                                <BoardCard
                                                    state={state}
                                                    factsId={`${facts}-${key}`}
                                                    columns={cardColumns}
                                                    linkColumn={linkColumn}
                                                    menu={menuTrigger}
                                                    handle={handle}
                                                />
                                            </parts.Item>
                                        )}
                                    </WithSnapshot>
                                );
                            })}
                        </Lane>
                    ))}
                    <CardMenu
                        controller={controller}
                        sheet={narrow}
                        cards={byKey}
                        actions={actions}
                        lanes={lanes}
                        laneOf={(state) => laneOf(board, state.record)}
                        canMove={(state) => editOf(state) !== null}
                        onMove={moveTo}
                    />
                </>
            ),
        },
        'div',
    );
    const tree = (
        <>
            <span id={instructions} hidden>
                {t(ordered ? 'table.board.instructions' : 'table.board.instructions_unordered')}
            </span>
            {lanesAndMenu}
        </>
    );
    return (
        <WithSnapshot source={rows.selection} select={isSelecting}>
            {(selecting) => (
                <div
                    data-selecting={selecting ? '' : undefined}
                    className={cn('group/board flex min-w-0 flex-col gap-2', isOnCard && 'px-4 pb-4')}
                >
                    {tree}
                </div>
            )}
        </WithSnapshot>
    );
}

// The save's own toast says it in place of the record's name. One in the host's words stays as it is, beside another.
function tellLeft(flash: Flash, label: string, body: string) {
    const toasts = flash.toasts ?? [];
    if (toasts.some(({ status }) => status === 'danger')) return;
    const own = toasts.find((toast) => toast.body === label);
    flash.toasts = own
        ? toasts.map((toast) => (toast === own ? { ...own, body } : toast))
        : [...toasts, { status: 'info', title: body }];
}

type LaneProps = Pick<Props, 'resource' | 'query' | 'loading' | 'onVisit'> & {
    lane: BoardLane;
    // How many of the column's records the page holds.
    shown: number;
    // Whether a card can be selected.
    selects: boolean;
    children: ReactNode;
};

function Lane({ lane, shown, selects, resource, query, loading, onVisit, children }: LaneProps) {
    const t = useTranslator();
    const Heading = resource.table.heading ? 'h3' : 'h2';
    const heading = useId();
    const label = lane.label ?? t('table.board.blank');
    const capped = cappedCount(lane.total, resource.table.countLimit);
    const size = query.perPage ?? resource.table.defaultPaginationPageOption;
    const asked = query.limits?.[lane.key] ?? size;
    // A column that holds fewer than it was asked for has reached the most that a page shows.
    const hasMore = !resource.table.withoutPagination && asked <= shown && (shown < lane.total || capped !== null);
    return (
        <section
            aria-labelledby={heading}
            className="flex w-72 shrink-0 snap-start flex-col rounded-xl bg-muted outline-ring/50 transition-colors duration-100 has-data-over:bg-accent has-data-over:outline-1 sm:max-w-88 sm:min-w-64 sm:flex-1 contrast-more:outline-1 dark:bg-muted/45"
        >
            <Heading className="flex items-center gap-2 px-3 pt-2.5 pb-1.5 text-sm font-medium">
                {lane.icon ? (
                    <Icon
                        name={lane.icon}
                        aria-hidden="true"
                        className={cn('size-4 shrink-0', colorClass(lane.color ?? 'gray', 'text'))}
                    />
                ) : (
                    lane.color && (
                        <span
                            aria-hidden="true"
                            className={cn('size-2 shrink-0 rounded-full', colorClass(lane.color, 'solid'))}
                        />
                    )
                )}
                <span id={heading} className="min-w-0 truncate">
                    {label}
                </span>
                <span className="ms-auto font-normal text-muted-foreground tabular-nums">
                    {capped === null ? lane.total : t('table.tabs.capped_count', { count: capped })}
                </span>
            </Heading>
            <div className="flex max-h-[70svh] flex-1 flex-col gap-2 overflow-y-auto px-2 pt-1 pb-2">
                <parts.Column
                    value={lane.key}
                    label={label}
                    unloaded={Math.max(0, lane.total - shown)}
                    aria-labelledby={heading}
                    aria-rowcount={capped === null ? lane.total : -1}
                    aria-multiselectable={selects || undefined}
                    className="flex min-h-16 flex-[1_0_auto] flex-col gap-2"
                >
                    {children}
                </parts.Column>
                {hasMore && (
                    <MoreCards
                        key={shown}
                        label={t('table.board.more_in', { column: label })}
                        loading={loading}
                        onMore={() => onVisit({ [`limits[${lane.key}]`]: shown + size })}
                    />
                )}
            </div>
        </section>
    );
}

// Loads the column's next records as it scrolls into view.
function MoreCards({ label, loading, onMore }: { label: string; loading: boolean; onMore: () => void }) {
    const t = useTranslator();
    const button = useRef<HTMLButtonElement>(null);
    const more = useEffectEvent(onMore);
    useEffect(() => {
        if (loading || !button.current) return;
        const observer = new IntersectionObserver(
            (entries) => {
                if (entries.at(-1)!.isIntersecting) more();
            },
            // Before the user reaches the end of the column, which scrolls on its own.
            { root: button.current.parentElement, rootMargin: '0px 0px 25% 0px' },
        );
        observer.observe(button.current);
        return () => observer.disconnect();
    }, [loading]);
    return (
        <Button ref={button} variant="ghost" size="sm" aria-label={label} disabled={loading} onClick={onMore}>
            {t('table.board.more')}
        </Button>
    );
}

function BoardHandle({ value, label, instructions }: { value: string; label: string; instructions: string }) {
    const t = useTranslator();
    return (
        <NameTip
            name={t('table.board.handle', { label })}
            render={
                <parts.Handle
                    value={value}
                    aria-describedby={instructions}
                    className="relative hit-area cursor-grab touch-none text-muted-foreground active:cursor-grabbing"
                    render={<Button variant="ghost" size="icon-xs" />}
                />
            }
        >
            <GripVerticalIcon aria-hidden="true" />
        </NameTip>
    );
}
