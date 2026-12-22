import {
    afterVisits,
    colorClass,
    keepPageOnRefusal,
    recordTitle,
    resourceCacheTag,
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
    laneOf,
    movedOrder,
    withMovedCard,
    type BoardLane,
    type BoardMove,
} from '@halogenhq/core/board';
import { cappedCount, type ListParams } from '@halogenhq/core/table';
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { createParts } from '@ui-sdk/react/primitive';
import { GripVerticalIcon } from 'lucide-react';
import { use, useCallback, useEffect, useEffectEvent, useId, useMemo, useRef, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { RecordCard, SelectCardsPage } from '@/components/table/data-table-cards';
import { RowsContext, type RowState } from '@/components/table/data-table-cells';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

const parts = createParts(boardPrimitive, { root: 'div', column: 'ul', item: 'li', handle: 'button' });

type PageProps = { records: Records; boardColumns?: BoardColumnRecords[] | null };

type Props = {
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
    selectable: boolean;
    loading: boolean;
    // Whether the cards of a column change places, which writes the table's own order.
    ordered: boolean;
    onVisit: (changes: ListParams) => void;
};

// A list's records in columns by the value of one of theirs, whose cards the user moves between them.
export function DataTableBoard({
    resource,
    base,
    board,
    columns,
    records,
    query,
    cards,
    shownColumns,
    linkColumn,
    selectable,
    loading,
    ordered,
    onVisit,
}: Props) {
    const t = useTranslator();
    const rows = use(RowsContext)!;
    const instructions = useId();
    const lanes = boardLanes(board, columns);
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

    const move = (moved: BoardMove) => {
        const state = byKey.get(moved.key);
        if (!state) return;
        const options: VisitOptions = {
            preserveScroll: true,
            preserveState: true,
            invalidateCacheTags: resourceCacheTag(resource.slug),
            onHttpException: keepPageOnRefusal(t, toast),
        };
        const keyName = resource.recordRouteKeyName;
        if (moved.from === moved.to) {
            const keys = movedOrder(records.data, keyName, moved);
            void afterVisits().then(() =>
                router.post(
                    `${base}/reorderings`,
                    { keys },
                    {
                        ...options,
                        optimistic: (props) => ({ records: withRecordOrder(props.records as Records, keyName, keys) }),
                    },
                ),
            );
            return;
        }
        const edit = editOf(state);
        if (!edit) return;
        void afterVisits().then(() =>
            router.patch(
                edit.url,
                { value: moved.to === '' ? null : moved.to, version: edit.version() ?? null },
                {
                    ...options,
                    optimistic: (props) => {
                        const { records, boardColumns } = withMovedCard(
                            props as unknown as PageProps,
                            board,
                            keyName,
                            moved,
                        );
                        return { records, boardColumns };
                    },
                    onError: (errors) => toast({ status: 'danger', title: Object.values(errors)[0] ?? '' }),
                },
            ),
        );
    };

    return (
        <div className="flex flex-col gap-2">
            {selectable && <SelectCardsPage />}
            <span id={instructions} hidden>
                {t('table.board.instructions')}
            </span>
            <parts.Root
                value={lists}
                onMove={move}
                ordered={ordered}
                message={boardMessage(t)}
                role="group"
                aria-label={resource.table.heading ?? resource.navigationLabel}
                aria-busy={loading}
                className={cn(
                    'flex items-start gap-3 overflow-x-auto pb-2 max-sm:-mx-4 max-sm:snap-x max-sm:snap-proximity max-sm:scroll-px-4 max-sm:px-4',
                    loading && 'opacity-60 transition-opacity duration-(--duration-fast)',
                )}
            >
                {({ lists: shown }: { lists: Record<string, string[]> }) =>
                    lanes.map((lane) => (
                        <Lane
                            key={lane.key}
                            lane={lane}
                            shown={lists[lane.key].length}
                            resource={resource}
                            query={query}
                            loading={loading}
                            onVisit={onVisit}
                        >
                            {(shown[lane.key] ?? []).map((key) => {
                                const state = byKey.get(key);
                                if (!state) return null;
                                const movable = canMove(state);
                                return (
                                    <parts.Item
                                        key={key}
                                        value={key}
                                        label={recordTitle(resource, state.record)}
                                        disabled={!movable}
                                        fixed={editOf(state) === null}
                                        className={cn(
                                            'rounded-lg data-dragging:opacity-40 data-drag-preview:opacity-100 data-drag-preview:shadow-lg data-moving:outline-2 data-moving:outline-offset-1 data-moving:outline-ring',
                                            movable && 'pointer-fine:cursor-grab',
                                        )}
                                    >
                                        <RecordCard
                                            as="div"
                                            state={state}
                                            columns={cardColumns}
                                            layout={undefined}
                                            linkColumn={linkColumn}
                                            selectable={selectable}
                                            footer={handle}
                                        />
                                    </parts.Item>
                                );
                            })}
                        </Lane>
                    ))
                }
            </parts.Root>
        </div>
    );
}

type LaneProps = Pick<Props, 'resource' | 'query' | 'loading' | 'onVisit'> & {
    lane: BoardLane;
    // How many of the column's records the page holds.
    shown: number;
    children: ReactNode;
};

function Lane({ lane, shown, resource, query, loading, onVisit, children }: LaneProps) {
    const t = useTranslator();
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
            className="flex w-72 shrink-0 snap-start flex-col rounded-xl border bg-muted sm:min-w-60 sm:flex-1"
        >
            <h3 className="flex items-center gap-2 px-3 pt-2.5 pb-1.5 text-sm font-medium">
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
            </h3>
            <div className="flex max-h-[70svh] flex-col gap-2 overflow-y-auto px-2 pt-1 pb-2">
                <parts.Column
                    value={lane.key}
                    label={label}
                    className="flex min-h-16 shrink-0 flex-col gap-2 rounded-lg data-over:outline-2 data-over:outline-offset-1 data-over:outline-ring/40"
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
    const name = t('table.board.handle', { label });
    return (
        <parts.Handle
            value={value}
            aria-label={name}
            aria-describedby={instructions}
            title={name}
            className="-ms-1.5 cursor-grab touch-none text-muted-foreground active:cursor-grabbing"
            render={<Button variant="ghost" size="icon-xs" />}
        >
            <GripVerticalIcon aria-hidden="true" />
        </parts.Handle>
    );
}
